//! V1 artifacts: one flat map per event, keyed by field name, with the kind in
//! a `type` key. These are the event types as they were when V1 was written;
//! only reading is kept.

use super::{MemtrackEventKindV2, MemtrackEventV2, StackRecordV2};
use libc::pid_t;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct MemtrackEventV1 {
    pub pid: pid_t,
    pub tid: pid_t,
    pub timestamp: u64,
    pub addr: u64,
    // The V1 wire format puts the kind's fields next to the event's.
    #[serde(flatten)]
    pub kind: MemtrackEventKindV1,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
pub enum MemtrackEventKindV1 {
    Malloc {
        size: u64,
        #[serde(default)]
        stack_hash: u64,
    },
    Free,
    Realloc {
        #[serde(default)]
        old_addr: Option<u64>,
        size: u64,
        #[serde(default)]
        stack_hash: u64,
    },
    Calloc {
        size: u64,
        #[serde(default)]
        stack_hash: u64,
    },
    AlignedAlloc {
        size: u64,
        #[serde(default)]
        stack_hash: u64,
    },
    Fork {
        parent_pid: pid_t,
    },
    Exec,
    Exit,
    Rss {
        member: i32,
        size: u64,
    },
    Rmap {
        member: i32,
        delta: i64,
    },
    Mmap {
        size: u64,
    },
    Munmap {
        size: u64,
    },
    Brk {
        size: u64,
    },
    Mapping {
        path: String,
        dev: u64,
        ino: u64,
        file_offset: u64,
        len: u64,
    },
    Stack {
        // The V1 wire format puts the record's fields next to the event's.
        #[serde(flatten)]
        record: Box<StackRecordV1>,
    },
}

#[derive(Deserialize)]
pub struct StackRecordV1 {
    pub hash: u64,
    pub sp: u64,
    pub regs: Vec<u64>,
    #[serde(with = "serde_bytes")]
    pub bytes: Vec<u8>,
    pub fp_chain: Vec<u64>,
    pub truncated: bool,
}

impl From<MemtrackEventV1> for MemtrackEventV2 {
    fn from(event: MemtrackEventV1) -> Self {
        Self {
            pid: event.pid,
            tid: event.tid,
            timestamp: event.timestamp,
            addr: event.addr,
            kind: event.kind.into(),
        }
    }
}

impl From<MemtrackEventKindV1> for MemtrackEventKindV2 {
    #[allow(deprecated)]
    fn from(kind: MemtrackEventKindV1) -> Self {
        use MemtrackEventKindV1 as V1;
        match kind {
            V1::Malloc { size, stack_hash } => Self::Malloc { size, stack_hash },
            V1::Free => Self::Free,
            V1::Realloc {
                old_addr,
                size,
                stack_hash,
            } => Self::Realloc {
                old_addr,
                size,
                stack_hash,
            },
            V1::Calloc { size, stack_hash } => Self::Calloc { size, stack_hash },
            V1::AlignedAlloc { size, stack_hash } => Self::AlignedAlloc { size, stack_hash },
            V1::Fork { parent_pid } => Self::Fork { parent_pid },
            V1::Exec => Self::Exec,
            V1::Exit => Self::Exit,
            V1::Rss { member, size } => Self::Rss { member, size },
            V1::Rmap { member, delta } => Self::Rmap { member, delta },
            V1::Mmap { size } => Self::Mmap { size },
            V1::Munmap { size } => Self::Munmap { size },
            V1::Brk { size } => Self::Brk { size },
            V1::Mapping {
                path,
                dev,
                ino,
                file_offset,
                len,
            } => Self::Mapping {
                path,
                dev,
                ino,
                file_offset,
                len,
            },
            V1::Stack { record } => Self::Stack {
                record: Box::new((*record).into()),
            },
        }
    }
}

impl From<StackRecordV1> for StackRecordV2 {
    fn from(record: StackRecordV1) -> Self {
        Self {
            hash: record.hash,
            sp: record.sp,
            regs: record.regs,
            bytes: record.bytes,
            fp_chain: record.fp_chain,
            truncated: record.truncated,
        }
    }
}
