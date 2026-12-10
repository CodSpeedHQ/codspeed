//! Memtrack event artifacts.
//!
//! [`MemtrackEvent`] aliases the current version ([`MemtrackEventV2`]). The
//! artifact name selects the reader ([`MemtrackFormat::from_path`]), and older
//! versions are upgraded through `From` impls.
//!
//! # Version history
//!
//! - **V1** (`MemtrackArtifact`): one flat map per event, keyed by field name,
//!   with the kind in a `type` key.
//! - **V2** (`MemtrackArtifactV2`): one array per event with the fields by
//!   position. The kind is `{ tag: [fields] }`, or a bare `tag` without
//!   fields, where the tag is the variant's position, so it is read before its
//!   payload. Upgradable from V1.
//!
//! When adding a version: add a `v{N}` module with `MemtrackEventV{N}` and its
//! kind and record types, a `From<V{N-1}>` impl, a [`MemtrackFormat`] variant,
//! update the aliases and the writer, and append an entry above.

use serde::{Deserialize, Serialize};
use std::io::{BufReader, Read, Write};

mod pipeline;
mod v1;
mod v2;
mod writer;

pub use pipeline::*;
pub use v2::{MemtrackEventKindV2, MemtrackEventV2, StackRecordV2};
pub use writer::*;

pub type MemtrackEvent = MemtrackEventV2;
pub type MemtrackEventKind = MemtrackEventKindV2;
pub type StackRecord = StackRecordV2;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemtrackArtifact {
    pub events: Vec<MemtrackEvent>,
}
impl super::ArtifactExt for MemtrackArtifact {
    fn name() -> &'static str {
        MemtrackFormat::V2.artifact_name()
    }

    fn encode_to_writer<W: Write>(&self, writer: W) -> anyhow::Result<()> {
        let mut writer = MemtrackWriter::new(writer)?;
        for event in &self.events {
            writer.write_event(event)?;
        }
        writer.finish()?;
        Ok(())
    }
}

/// Artifact versions; see the module docs for the wire format of each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemtrackFormat {
    /// Read as `MemtrackEventV1` and upgraded to [`MemtrackEventV2`].
    V1,
    /// Read and written as [`MemtrackEventV2`].
    V2,
}

impl MemtrackFormat {
    fn artifact_name(self) -> &'static str {
        match self {
            Self::V1 => "MemtrackArtifact",
            Self::V2 => "MemtrackArtifactV2",
        }
    }

    /// Accept both `<artifact>.msgpack` and `<prefix>.<artifact>.msgpack`.
    pub fn from_path(path: &std::path::Path) -> Option<Self> {
        let stem = path.file_name()?.to_str()?.strip_suffix(".msgpack")?;
        let name = stem.rsplit('.').next()?;
        [Self::V1, Self::V2]
            .into_iter()
            .find(|v| v.artifact_name() == name)
    }

    #[allow(clippy::type_complexity)]
    pub fn decode_streamed<R: std::io::Read>(
        self,
        reader: R,
    ) -> anyhow::Result<MemtrackEventStream<BufReader<zstd::Decoder<'static, BufReader<R>>>>> {
        // The msgpack decoder reads a few bytes per call, so the decompressed
        // stream is buffered rather than read straight from the zstd decoder.
        // The buffer is sized well above a stack record's 8 KiB byte field.
        const BUFFER_SIZE: usize = 1024 * 1024;

        let decoder = zstd::Decoder::new(reader)?;
        Ok(MemtrackEventStream {
            format: self,
            deserializer: rmp_serde::Deserializer::new(BufReader::with_capacity(
                BUFFER_SIZE,
                decoder,
            )),
        })
    }

    /// Find the events that place modules in processes: executable mappings,
    /// and the forks and execs that inherit or drop them. Offline stack
    /// attribution needs these few events out of the whole artifact.
    ///
    /// Events are returned in artifact order. A truncated artifact yields the
    /// events before the cut.
    pub fn decode_module_events(self, artifact: &[u8]) -> anyhow::Result<Vec<MemtrackEvent>> {
        use rayon::prelude::*;

        // The encoder writes self-contained zstd frames: split on them and
        // decode the frames in parallel. Collecting in frame order keeps the
        // artifact order.
        let (frames, tail) = split_zstd_frames(artifact);
        let mut events = frames
            .par_iter()
            .map(|frame| module_events_in_frame(self, frame))
            .collect::<anyhow::Result<Vec<_>>>()?
            .concat();
        // A truncated last frame cannot be split off; stream it on its own.
        events.extend(
            self.decode_streamed(tail)?
                .filter(|event| event.kind.is_module_event()),
        );
        Ok(events)
    }

    pub fn is_empty<R: std::io::Read>(self, reader: R) -> bool {
        let Ok(mut stream) = self.decode_streamed(reader) else {
            return true;
        };
        stream.next().is_none()
    }
}

/// Split an artifact into its complete zstd frames, plus the unsplittable rest.
fn split_zstd_frames(mut artifact: &[u8]) -> (Vec<&[u8]>, &[u8]) {
    let mut frames = Vec::new();
    while let Ok(len) = zstd::zstd_safe::find_frame_compressed_size(artifact) {
        let (frame, rest) = artifact.split_at(len);
        frames.push(frame);
        artifact = rest;
    }
    (frames, artifact)
}

/// Stream one frame and return its module events, holding one decoded event
/// at a time however large the frame decompresses. Like
/// [`MemtrackEventStream`], reading stops at the first event that fails to
/// decode.
fn module_events_in_frame(
    format: MemtrackFormat,
    frame: &[u8],
) -> anyhow::Result<Vec<MemtrackEvent>> {
    Ok(format
        .decode_streamed(frame)?
        .filter(|event| event.kind.is_module_event())
        .collect())
}

pub struct MemtrackEventStream<R: Read> {
    format: MemtrackFormat,
    deserializer: rmp_serde::Deserializer<rmp_serde::decode::ReadReader<R>>,
}

impl<R: Read> Iterator for MemtrackEventStream<R> {
    type Item = MemtrackEvent;

    fn next(&mut self) -> Option<Self::Item> {
        match self.format {
            MemtrackFormat::V1 => v1::MemtrackEventV1::deserialize(&mut self.deserializer)
                .ok()
                .map(Into::into),
            MemtrackFormat::V2 => MemtrackEvent::deserialize(&mut self.deserializer).ok(),
        }
    }
}

#[cfg(test)]
mod tests {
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

    #[test]
    fn v2_writer_puts_the_variant_tag_before_positional_fields() -> anyhow::Result<()> {
        // msgpack: 0x95 is a 5-element array, 0x81 a 1-entry map, 0x92 a
        // 2-element array; small integers are their own byte.
        for (kind, expected) in [
            (
                MemtrackEventKind::Malloc {
                    size: 64,
                    stack_hash: 0,
                },
                vec![0x95, 1, 2, 3, 4, 0x81, 0, 0x92, 64, 0],
            ),
            (MemtrackEventKind::Free, vec![0x95, 1, 2, 3, 4, 1]),
        ] {
            let event = MemtrackEvent {
                pid: 1,
                tid: 2,
                timestamp: 3,
                addr: 4,
                kind,
            };
            let mut writer = MemtrackWriter::new(Vec::new())?;
            writer.write_event(&event)?;
            let raw = zstd::decode_all(&writer.finish()?[..])?;
            assert_eq!(raw, expected);
        }
        Ok(())
    }

    /// The bytes are the wire format: written artifacts break if a variant or
    /// a field moves. Distinct field values pin each field's position.
    #[test]
    #[allow(deprecated)]
    fn v2_kinds_keep_their_wire_bytes() -> anyhow::Result<()> {
        // msgpack: 0x81 is a 1-entry map, 0x9N an N-element array, 0xa3 a
        // 3-byte string, 0xc4 a byte string, 0xc3 true; small integers are
        // their own byte and -6 is 0xfa.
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
                vec![0x81, 0, 0x92, 5, 6],
            ),
            (MemtrackEventKind::Free, vec![1]),
            (
                MemtrackEventKind::Realloc {
                    old_addr: Some(5),
                    size: 6,
                    stack_hash: 7,
                },
                vec![0x81, 2, 0x93, 5, 6, 7],
            ),
            (
                MemtrackEventKind::Calloc {
                    size: 5,
                    stack_hash: 6,
                },
                vec![0x81, 3, 0x92, 5, 6],
            ),
            (
                MemtrackEventKind::AlignedAlloc {
                    size: 5,
                    stack_hash: 6,
                },
                vec![0x81, 4, 0x92, 5, 6],
            ),
            (
                MemtrackEventKind::Fork { parent_pid: 5 },
                vec![0x81, 5, 0x91, 5],
            ),
            (MemtrackEventKind::Exec, vec![6]),
            (MemtrackEventKind::Exit, vec![7]),
            (
                MemtrackEventKind::Rss { member: 5, size: 6 },
                vec![0x81, 8, 0x92, 5, 6],
            ),
            (
                MemtrackEventKind::Rmap {
                    member: 5,
                    delta: -6,
                },
                vec![0x81, 9, 0x92, 5, 0xfa],
            ),
            (MemtrackEventKind::Mmap { size: 5 }, vec![0x81, 10, 0x91, 5]),
            (
                MemtrackEventKind::Munmap { size: 5 },
                vec![0x81, 11, 0x91, 5],
            ),
            (MemtrackEventKind::Brk { size: 5 }, vec![0x81, 12, 0x91, 5]),
            (
                MemtrackEventKind::Mapping {
                    path: "lib".into(),
                    dev: 5,
                    ino: 6,
                    file_offset: 7,
                    len: 8,
                },
                vec![0x81, 13, 0x95, 0xa3, b'l', b'i', b'b', 5, 6, 7, 8],
            ),
            (
                MemtrackEventKind::Stack {
                    record: Box::new(record),
                },
                vec![
                    0x81, 14, 0x91, 0x96, 5, 6, 0x92, 7, 8, 0xc4, 2, 9, 10, 0x91, 11, 0xc3,
                ],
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
}
