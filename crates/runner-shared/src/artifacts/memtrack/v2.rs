//! V2 artifacts: one array per event with the fields by position. The kind is
//! `{ name: [fields] }`, or a bare `name` without fields, so its variant is
//! read before its payload.

use libc::pid_t;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MemtrackEventV2 {
    pub pid: pid_t,
    pub tid: pid_t,
    pub timestamp: u64,
    pub addr: u64,
    pub kind: MemtrackEventKindV2,
}

/// V2 artifacts store the variant by name and its fields by position: never
/// rename a variant, only append fields, and give an appended field a default
/// so earlier artifacts still decode.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum MemtrackEventKindV2 {
    Malloc {
        size: u64,
        stack_hash: u64,
    },
    Free,
    Realloc {
        old_addr: Option<u64>,
        size: u64,
        stack_hash: u64,
    },
    Calloc {
        size: u64,
        stack_hash: u64,
    },
    AlignedAlloc {
        size: u64,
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
    /// No longer emitted, kept so artifacts written by older memtrack versions still decode.
    #[deprecated(note = "mapping events are not emitted anymore")]
    Mmap {
        size: u64,
    },
    /// No longer emitted, kept so artifacts written by older memtrack versions still decode.
    #[deprecated(note = "mapping events are not emitted anymore")]
    Munmap {
        size: u64,
    },
    /// No longer emitted, kept so artifacts written by older memtrack versions still decode.
    #[deprecated(note = "mapping events are not emitted anymore")]
    Brk {
        size: u64,
    },
    /// One executable file mapping from a native PERF_RECORD_MMAP2 record.
    /// The common event header carries its address, process, and timestamp.
    Mapping {
        path: String,
        dev: u64,
        ino: u64,
        file_offset: u64,
        len: u64,
    },

    Stack {
        // Box keeps the kind enum small across millions of events.
        record: Box<StackRecordV2>,
    },
}

impl MemtrackEventKindV2 {
    /// Whether the event places modules in processes: an executable mapping,
    /// or a fork or exec that inherits or drops them.
    pub fn is_module_event(&self) -> bool {
        matches!(self, Self::Mapping { .. } | Self::Fork { .. } | Self::Exec)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StackRecordV2 {
    pub hash: u64,
    /// User stack pointer the copy starts at.
    pub sp: u64,
    /// Registers by DWARF number for the capturing architecture; 33 entries on x86_64.
    pub regs: Vec<u64>,
    /// Raw stack bytes read upward from `sp`.
    #[serde(with = "serde_bytes")]
    pub bytes: Vec<u8>,
    /// In-kernel frame-pointer walk, innermost first; empty when unavailable.
    pub fp_chain: Vec<u64>,
    /// The copy filled its budget, so stack above it was not captured.
    pub truncated: bool,
}
