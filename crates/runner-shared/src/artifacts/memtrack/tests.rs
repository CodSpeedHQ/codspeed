use crate::artifacts::ArtifactExt;

use super::*;
use libc::pid_t;
use std::io::Cursor;

#[test]
fn identifies_artifact_format_by_complete_file_name_component() {
    use std::path::Path;
    for (name, expected) in [
        ("MemtrackArtifact.msgpack", Some(MemtrackFormat::V1)),
        ("42.MemtrackArtifact.msgpack", Some(MemtrackFormat::V1)),
        ("MemtrackArtifactV2.msgpack", Some(MemtrackFormat::V2)),
        ("42.MemtrackArtifactV2.msgpack", Some(MemtrackFormat::V2)),
        ("42.NotMemtrackArtifact.msgpack", None),
        ("42.MemtrackArtifact.msgpack.bak", None),
    ] {
        assert_eq!(MemtrackFormat::from_path(Path::new(name)), expected);
    }
}

#[test]
fn test_decode_streamed() -> anyhow::Result<()> {
    let events = vec![
        MemtrackEvent {
            pid: 1,
            tid: 11,
            timestamp: 100,
            addr: 0x10,
            kind: MemtrackEventKind::Malloc {
                size: 64,
                stack_hash: 0,
            },
        },
        MemtrackEvent {
            pid: 1,
            tid: 12,
            timestamp: 200,
            addr: 0x20,
            kind: MemtrackEventKind::Free,
        },
        MemtrackEvent {
            pid: 1,
            tid: 11,
            timestamp: 300,
            addr: 0,
            kind: MemtrackEventKind::Rss {
                member: 1,
                size: 40960,
            },
        },
        MemtrackEvent {
            pid: 1,
            tid: 11,
            timestamp: 400,
            addr: 0x400000,
            kind: MemtrackEventKind::Mapping {
                path: "/usr/lib/libexample.so".into(),
                dev: 0x0801,
                ino: 0x1234,
                file_offset: 0x1000,
                len: 0x2000,
            },
        },
        MemtrackEvent {
            pid: 1,
            tid: 11,
            timestamp: 500,
            addr: 0x30,
            kind: MemtrackEventKind::Realloc {
                old_addr: None,
                size: 128,
                stack_hash: 7,
            },
        },
        MemtrackEvent {
            pid: 1,
            tid: 11,
            timestamp: 600,
            addr: 0,
            kind: MemtrackEventKind::Rmap {
                member: 1,
                delta: -70_000,
            },
        },
        MemtrackEvent {
            pid: 1,
            tid: 11,
            timestamp: 700,
            addr: 0,
            kind: MemtrackEventKind::Stack {
                record: Box::new(StackRecord {
                    hash: 7,
                    sp: 0x7fff_0000,
                    regs: vec![1; 33],
                    bytes: vec![0xab; 4096],
                    fp_chain: vec![0x5555_0000, 0x5555_0010],
                    truncated: true,
                }),
            },
        },
    ];

    let artifact = MemtrackArtifact {
        events: events.clone(),
    };
    let mut buf = Vec::new();
    artifact.encode_to_writer(&mut buf)?;

    let stream = MemtrackFormat::V2.decode_streamed(Cursor::new(buf))?;
    let collected: Vec<_> = stream.collect();
    assert_eq!(collected, events);

    Ok(())
}

/// `v2_kinds_keep_their_wire_bytes` pins the kind bytes; this pins the event
/// around it.
#[test]
fn v2_writer_writes_event_fields_by_position() -> anyhow::Result<()> {
    let event = MemtrackEvent {
        pid: 1,
        tid: 2,
        timestamp: 3,
        addr: 4,
        kind: MemtrackEventKind::Free,
    };
    let mut writer = MemtrackWriter::new(Vec::new())?;
    writer.write_event(&event)?;
    let raw = zstd::decode_all(&writer.finish()?[..])?;
    // msgpack: 0x95 is a 5-element array; small integers are their own byte.
    assert_eq!(
        raw,
        [&[0x95, 1, 2, 3, 4][..], &variant_name("Free")].concat()
    );
    Ok(())
}

/// msgpack string of a variant name: 0xa0 | length, then the bytes.
fn variant_name(variant: &str) -> Vec<u8> {
    [&[0xa0 | variant.len() as u8][..], variant.as_bytes()].concat()
}

/// A variant with fields: a 1-entry map (0x81) from its name to its fields.
fn variant_with_fields(variant: &str, fields: &[u8]) -> Vec<u8> {
    [&[0x81][..], &variant_name(variant), fields].concat()
}

/// The bytes are the wire format: written artifacts break if a variant is
/// renamed or a field moves. Distinct field values pin each field's position.
#[test]
#[allow(deprecated)]
fn v2_kinds_keep_their_wire_bytes() -> anyhow::Result<()> {
    // msgpack: 0x9N is an N-element array, 0xa3 a 3-byte string, 0xc4 a byte
    // string, 0xc3 true; small integers are their own byte and -6 is 0xfa.
    let record = StackRecord {
        hash: 5,
        sp: 6,
        regs: vec![7, 8],
        bytes: vec![9, 10],
        fp_chain: vec![11],
        truncated: true,
    };
    let kinds = [
        (
            MemtrackEventKind::Malloc {
                size: 5,
                stack_hash: 6,
            },
            variant_with_fields("Malloc", &[0x92, 5, 6]),
        ),
        (MemtrackEventKind::Free, variant_name("Free")),
        (
            MemtrackEventKind::Realloc {
                old_addr: Some(5),
                size: 6,
                stack_hash: 7,
            },
            variant_with_fields("Realloc", &[0x93, 5, 6, 7]),
        ),
        (
            MemtrackEventKind::Calloc {
                size: 5,
                stack_hash: 6,
            },
            variant_with_fields("Calloc", &[0x92, 5, 6]),
        ),
        (
            MemtrackEventKind::AlignedAlloc {
                size: 5,
                stack_hash: 6,
            },
            variant_with_fields("AlignedAlloc", &[0x92, 5, 6]),
        ),
        (
            MemtrackEventKind::Fork { parent_pid: 5 },
            variant_with_fields("Fork", &[0x91, 5]),
        ),
        (MemtrackEventKind::Exec, variant_name("Exec")),
        (MemtrackEventKind::Exit, variant_name("Exit")),
        (
            MemtrackEventKind::Rss { member: 5, size: 6 },
            variant_with_fields("Rss", &[0x92, 5, 6]),
        ),
        (
            MemtrackEventKind::Rmap {
                member: 5,
                delta: -6,
            },
            variant_with_fields("Rmap", &[0x92, 5, 0xfa]),
        ),
        (
            MemtrackEventKind::Mmap { size: 5 },
            variant_with_fields("Mmap", &[0x91, 5]),
        ),
        (
            MemtrackEventKind::Munmap { size: 5 },
            variant_with_fields("Munmap", &[0x91, 5]),
        ),
        (
            MemtrackEventKind::Brk { size: 5 },
            variant_with_fields("Brk", &[0x91, 5]),
        ),
        (
            MemtrackEventKind::Mapping {
                path: "lib".into(),
                dev: 5,
                ino: 6,
                file_offset: 7,
                len: 8,
            },
            variant_with_fields("Mapping", &[0x95, 0xa3, b'l', b'i', b'b', 5, 6, 7, 8]),
        ),
        (
            MemtrackEventKind::Stack {
                record: Box::new(record),
            },
            variant_with_fields(
                "Stack",
                &[0x91, 0x96, 5, 6, 0x92, 7, 8, 0xc4, 2, 9, 10, 0x91, 11, 0xc3],
            ),
        ),
    ];

    for (kind, expected) in kinds {
        assert_eq!(rmp_serde::to_vec(&kind)?, expected, "{kind:?}");
        assert_eq!(rmp_serde::from_slice::<MemtrackEventKind>(&expected)?, kind);
    }
    Ok(())
}

#[test]
fn reads_flat_v1_payloads() -> anyhow::Result<()> {
    use serde_json::json;

    // JSON has no byte strings, and V1 wrote the stack bytes as one.
    #[derive(serde::Serialize)]
    struct StackV1<'a> {
        pid: pid_t,
        tid: pid_t,
        timestamp: u64,
        addr: u64,
        r#type: &'a str,
        hash: u64,
        sp: u64,
        regs: &'a [u64],
        #[serde(with = "serde_bytes")]
        bytes: &'a [u8],
        fp_chain: &'a [u64],
        truncated: bool,
    }

    let scalar_kinds = [
        (
            json!({ "type": "Malloc", "size": 7 }),
            MemtrackEventKind::Malloc {
                size: 7,
                stack_hash: 0,
            },
        ),
        (
            json!({ "type": "Malloc", "size": 7, "stack_hash": 0xCAFE_BABE_u64 }),
            MemtrackEventKind::Malloc {
                size: 7,
                stack_hash: 0xCAFE_BABE,
            },
        ),
        (json!({ "type": "Free" }), MemtrackEventKind::Free),
        (
            json!({ "type": "Realloc", "old_addr": 0x1000, "size": 42 }),
            MemtrackEventKind::Realloc {
                old_addr: Some(0x1000),
                size: 42,
                stack_hash: 0,
            },
        ),
        (
            json!({ "type": "Realloc", "size": 42, "stack_hash": 0x1234 }),
            MemtrackEventKind::Realloc {
                old_addr: None,
                size: 42,
                stack_hash: 0x1234,
            },
        ),
        (
            json!({ "type": "Calloc", "size": 9 }),
            MemtrackEventKind::Calloc {
                size: 9,
                stack_hash: 0,
            },
        ),
        (
            json!({ "type": "AlignedAlloc", "size": 9 }),
            MemtrackEventKind::AlignedAlloc {
                size: 9,
                stack_hash: 0,
            },
        ),
        (
            json!({ "type": "Fork", "parent_pid": 3 }),
            MemtrackEventKind::Fork { parent_pid: 3 },
        ),
        (json!({ "type": "Exec" }), MemtrackEventKind::Exec),
        (json!({ "type": "Exit" }), MemtrackEventKind::Exit),
        (
            json!({ "type": "Rss", "member": 1, "size": 4096 }),
            MemtrackEventKind::Rss {
                member: 1,
                size: 4096,
            },
        ),
        (
            json!({ "type": "Rmap", "member": 1, "delta": -70_000 }),
            MemtrackEventKind::Rmap {
                member: 1,
                delta: -70_000,
            },
        ),
        (
            json!({
                "type": "Mapping",
                "path": "/usr/lib/libexample.so",
                "dev": 0x0801,
                "ino": 0x1234,
                "file_offset": 0x1000,
                "len": 0x2000,
            }),
            MemtrackEventKind::Mapping {
                path: "/usr/lib/libexample.so".into(),
                dev: 0x0801,
                ino: 0x1234,
                file_offset: 0x1000,
                len: 0x2000,
            },
        ),
    ];
    let record = StackRecord {
        hash: 0xDEAD_BEEF,
        sp: 0x7FFF_0000,
        regs: vec![0; 33],
        bytes: vec![1, 2, 3, 4],
        fp_chain: vec![0x1000, 0x2000],
        truncated: false,
    };

    let mut msgpack = Vec::new();
    let mut expected_kinds = Vec::new();
    for (payload, kind) in scalar_kinds {
        let mut event = json!({ "pid": -7, "tid": 42, "timestamp": 0xDEAD, "addr": 0xBEEF });
        event
            .as_object_mut()
            .unwrap()
            .extend(payload.as_object().unwrap().clone());
        rmp_serde::encode::write(&mut msgpack, &event)?;
        expected_kinds.push(kind);
    }
    rmp_serde::encode::write_named(
        &mut msgpack,
        &StackV1 {
            pid: -7,
            tid: 42,
            timestamp: 0xDEAD,
            addr: 0xBEEF,
            r#type: "Stack",
            hash: record.hash,
            sp: record.sp,
            regs: &record.regs,
            bytes: &record.bytes,
            fp_chain: &record.fp_chain,
            truncated: record.truncated,
        },
    )?;
    expected_kinds.push(MemtrackEventKind::Stack {
        record: Box::new(record),
    });

    let artifact = zstd::encode_all(&msgpack[..], 0)?;
    let decoded: Vec<_> = MemtrackFormat::V1
        .decode_streamed(Cursor::new(artifact))?
        .collect();
    let expected: Vec<_> = expected_kinds
        .into_iter()
        .map(|kind| MemtrackEvent {
            pid: -7,
            tid: 42,
            timestamp: 0xDEAD,
            addr: 0xBEEF,
            kind,
        })
        .collect();
    assert_eq!(decoded, expected);
    Ok(())
}

#[test]
fn concatenated_frames_decode_in_order() -> anyhow::Result<()> {
    let events: Vec<_> = (0..2500)
        .map(|i| MemtrackEvent {
            pid: 1,
            tid: 1,
            timestamp: i,
            addr: i,
            kind: MemtrackEventKind::Malloc {
                size: i,
                stack_hash: 0,
            },
        })
        .collect();

    let mut file = Vec::new();
    for batch in events.chunks(1000) {
        let mut writer = MemtrackWriter::new(Vec::<u8>::new())?;
        for event in batch {
            writer.write_event(event)?;
        }
        let frame = writer.finish()?;
        file.extend_from_slice(&frame);
    }

    let decoded: Vec<_> = MemtrackFormat::V2
        .decode_streamed(Cursor::new(file))?
        .collect();
    assert_eq!(decoded, events);

    Ok(())
}

/// Every event kind, with stack payloads, across several frames and a
/// last frame cut short: the parallel frame decoder must find exactly what
/// a full streamed decode filtered to module events finds.
#[test]
fn module_events_match_a_filtered_full_decode() -> anyhow::Result<()> {
    let kinds = [
        MemtrackEventKind::Malloc {
            size: 64,
            stack_hash: 7,
        },
        MemtrackEventKind::Free,
        MemtrackEventKind::Realloc {
            old_addr: Some(0x10),
            size: 128,
            stack_hash: 0,
        },
        MemtrackEventKind::Stack {
            record: Box::new(StackRecord {
                hash: 7,
                sp: 0x7fff_0000,
                regs: vec![1; 33],
                bytes: vec![0xab; 4096],
                fp_chain: vec![0x5555_0000, 0x5555_0010],
                truncated: true,
            }),
        },
        MemtrackEventKind::Fork { parent_pid: 1 },
        MemtrackEventKind::Exec,
        MemtrackEventKind::Rss {
            member: 1,
            size: 4096,
        },
        MemtrackEventKind::Mapping {
            path: "/usr/lib/libexample.so".into(),
            dev: 0x0800_0001,
            ino: 42,
            file_offset: 0x1000,
            len: 0x2000,
        },
        MemtrackEventKind::Exit,
        MemtrackEventKind::Rmap {
            member: 1,
            delta: -70_000,
        },
    ];
    let events: Vec<_> = (0..3000u64)
        .map(|i| MemtrackEvent {
            pid: 2,
            tid: 3,
            timestamp: i,
            addr: i * 16,
            kind: kinds[i as usize % kinds.len()].clone(),
        })
        .collect();

    let mut artifact = Vec::new();
    for batch in events.chunks(1000) {
        let mut writer = MemtrackWriter::new(Vec::<u8>::new())?;
        for event in batch {
            writer.write_event(event)?;
        }
        artifact.extend_from_slice(&writer.finish()?);
    }
    let truncated = &artifact[..artifact.len() - 64];

    for artifact in [&artifact[..], truncated] {
        let expected: Vec<_> = MemtrackFormat::V2
            .decode_streamed(artifact)?
            .filter(|event| event.kind.is_module_event())
            .collect();
        assert!(!expected.is_empty());
        assert_eq!(MemtrackFormat::V2.decode_module_events(artifact)?, expected);
    }
    Ok(())
}

#[test]
fn test_artifact_is_empty() -> anyhow::Result<()> {
    let artifact = MemtrackArtifact { events: vec![] };

    let mut buf = Vec::new();
    artifact.encode_to_writer(&mut buf)?;

    let reader = Cursor::new(buf);
    assert!(MemtrackFormat::V2.is_empty(reader));

    Ok(())
}

#[test]
fn test_deserialize_realloc_compat() -> anyhow::Result<()> {
    // The file contains a single serialized event using the old format without `old_addr`:
    // MemtrackEventKind::Realloc { size: 42 }
    let buf = include_bytes!("../../../testdata/realloc.MemtrackArtifact.msgpack");
    assert_eq!(
        MemtrackFormat::V1
            .decode_streamed(Cursor::new(buf))?
            .count(),
        1
    );

    let event = MemtrackFormat::V1
        .decode_streamed(Cursor::new(buf))?
        .next()
        .unwrap();
    assert!(matches!(
        event.kind,
        MemtrackEventKind::Realloc {
            old_addr: None,
            size: 42,
            stack_hash: 0,
        }
    ));

    Ok(())
}

#[test]
#[allow(deprecated)]
fn test_deserialize_mapping_events_compat() -> anyhow::Result<()> {
    // Artifact written by a memtrack version that still emitted mmap/munmap/brk events,
    // followed by a malloc: an unknown variant would end the stream and drop the tail.
    let buf = include_bytes!("../../../testdata/mappings.MemtrackArtifact.msgpack");
    let kinds: Vec<_> = MemtrackFormat::V1
        .decode_streamed(Cursor::new(buf))?
        .map(|event| event.kind)
        .collect();

    assert_eq!(
        kinds,
        vec![
            MemtrackEventKind::Mmap { size: 4096 },
            MemtrackEventKind::Munmap { size: 4096 },
            MemtrackEventKind::Brk { size: 8192 },
            MemtrackEventKind::Malloc {
                size: 64,
                stack_hash: 0,
            },
        ]
    );

    Ok(())
}
