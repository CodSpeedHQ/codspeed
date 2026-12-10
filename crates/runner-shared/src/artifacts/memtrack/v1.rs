//! Reader for V1 artifacts: one flat map per event, keyed by field name, where
//! the `type` key says which of the other keys the event carries.

use super::{MemtrackEvent, MemtrackEventKind, StackRecord};
use libc::pid_t;
use serde::Deserialize;

/// One V1 event. The payload fields of every kind sit side by side, so the map
/// is read in one pass wherever `type` is in it. A payload field the event
/// does not carry reads as its default.
#[derive(Deserialize)]
pub(super) struct EventV1 {
    pid: pid_t,
    tid: pid_t,
    timestamp: u64,
    addr: u64,
    #[serde(rename = "type")]
    kind: KindV1,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    stack_hash: u64,
    #[serde(default)]
    old_addr: Option<u64>,
    #[serde(default)]
    parent_pid: pid_t,
    #[serde(default)]
    member: i32,
    #[serde(default)]
    delta: i64,
    #[serde(default)]
    path: String,
    #[serde(default)]
    dev: u64,
    #[serde(default)]
    ino: u64,
    #[serde(default)]
    file_offset: u64,
    #[serde(default)]
    len: u64,
    #[serde(default)]
    hash: u64,
    #[serde(default)]
    sp: u64,
    #[serde(default)]
    regs: Vec<u64>,
    #[serde(default, with = "serde_bytes")]
    bytes: Vec<u8>,
    #[serde(default)]
    fp_chain: Vec<u64>,
    #[serde(default)]
    truncated: bool,
}

#[derive(Deserialize)]
enum KindV1 {
    Malloc,
    Free,
    Realloc,
    Calloc,
    AlignedAlloc,
    Fork,
    Exec,
    Exit,
    Rss,
    Rmap,
    Mmap,
    Munmap,
    Brk,
    Mapping,
    Stack,
}

impl From<EventV1> for MemtrackEvent {
    #[allow(deprecated)]
    fn from(event: EventV1) -> Self {
        let EventV1 {
            size,
            stack_hash,
            member,
            ..
        } = event;
        let kind = match event.kind {
            KindV1::Malloc => MemtrackEventKind::Malloc { size, stack_hash },
            KindV1::Free => MemtrackEventKind::Free,
            KindV1::Realloc => MemtrackEventKind::Realloc {
                old_addr: event.old_addr,
                size,
                stack_hash,
            },
            KindV1::Calloc => MemtrackEventKind::Calloc { size, stack_hash },
            KindV1::AlignedAlloc => MemtrackEventKind::AlignedAlloc { size, stack_hash },
            KindV1::Fork => MemtrackEventKind::Fork {
                parent_pid: event.parent_pid,
            },
            KindV1::Exec => MemtrackEventKind::Exec,
            KindV1::Exit => MemtrackEventKind::Exit,
            KindV1::Rss => MemtrackEventKind::Rss { member, size },
            KindV1::Rmap => MemtrackEventKind::Rmap {
                member,
                delta: event.delta,
            },
            KindV1::Mmap => MemtrackEventKind::Mmap { size },
            KindV1::Munmap => MemtrackEventKind::Munmap { size },
            KindV1::Brk => MemtrackEventKind::Brk { size },
            KindV1::Mapping => MemtrackEventKind::Mapping {
                path: event.path,
                dev: event.dev,
                ino: event.ino,
                file_offset: event.file_offset,
                len: event.len,
            },
            KindV1::Stack => MemtrackEventKind::Stack {
                record: Box::new(StackRecord {
                    hash: event.hash,
                    sp: event.sp,
                    regs: event.regs,
                    bytes: event.bytes,
                    fp_chain: event.fp_chain,
                    truncated: event.truncated,
                }),
            },
        };
        MemtrackEvent {
            pid: event.pid,
            tid: event.tid,
            timestamp: event.timestamp,
            addr: event.addr,
            kind,
        }
    }
}
