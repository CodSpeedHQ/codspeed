//! V2 artifacts: one array per event with the fields by position. The kind is
//! `{ tag: [fields] }`, or a bare `tag` without fields, so its tag is read
//! before its payload.

use libc::pid_t;
use serde::ser::SerializeMap;
use serde::{Deserialize, Serialize, Serializer};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MemtrackEventV2 {
    pub pid: pid_t,
    pub tid: pid_t,
    pub timestamp: u64,
    pub addr: u64,
    pub kind: MemtrackEventKindV2,
}

/// V2 artifacts store the variant by its position (`Tag`) and its fields by
/// position: only append variants and fields, and give an appended field a
/// default so earlier artifacts still decode.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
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

/// Wire tag of each kind. The derived `Deserialize` maps an integer tag to the
/// variant at that position, so this lists the variants in declaration order.
#[repr(u8)]
enum Tag {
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

/// Writes the integer `Tag` instead of the variant name, which rmp-serde
/// always writes.
impl Serialize for MemtrackEventKindV2 {
    #[allow(deprecated)]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Malloc { size, stack_hash } => {
                tagged(serializer, Tag::Malloc, &(size, stack_hash))
            }
            Self::Free => serializer.serialize_u8(Tag::Free as u8),
            Self::Realloc {
                old_addr,
                size,
                stack_hash,
            } => tagged(serializer, Tag::Realloc, &(old_addr, size, stack_hash)),
            Self::Calloc { size, stack_hash } => {
                tagged(serializer, Tag::Calloc, &(size, stack_hash))
            }
            Self::AlignedAlloc { size, stack_hash } => {
                tagged(serializer, Tag::AlignedAlloc, &(size, stack_hash))
            }
            Self::Fork { parent_pid } => tagged(serializer, Tag::Fork, &(parent_pid,)),
            Self::Exec => serializer.serialize_u8(Tag::Exec as u8),
            Self::Exit => serializer.serialize_u8(Tag::Exit as u8),
            Self::Rss { member, size } => tagged(serializer, Tag::Rss, &(member, size)),
            Self::Rmap { member, delta } => tagged(serializer, Tag::Rmap, &(member, delta)),
            Self::Mmap { size } => tagged(serializer, Tag::Mmap, &(size,)),
            Self::Munmap { size } => tagged(serializer, Tag::Munmap, &(size,)),
            Self::Brk { size } => tagged(serializer, Tag::Brk, &(size,)),
            Self::Mapping {
                path,
                dev,
                ino,
                file_offset,
                len,
            } => tagged(
                serializer,
                Tag::Mapping,
                &(path, dev, ino, file_offset, len),
            ),
            Self::Stack { record } => tagged(serializer, Tag::Stack, &(record,)),
        }
    }
}

/// Write `{ tag: fields }`, the shape the derived `Deserialize` reads as a
/// variant with fields.
fn tagged<S: Serializer>(
    serializer: S,
    tag: Tag,
    fields: &impl Serialize,
) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(Some(1))?;
    map.serialize_entry(&(tag as u8), fields)?;
    map.end()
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
