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
//!   position. The kind is `{ name: [fields] }`, or a bare `name` without
//!   fields, so the variant is read before its payload. Upgradable from V1.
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
mod tests;
