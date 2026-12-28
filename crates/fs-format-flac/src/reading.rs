//! `Reading`: the facts of a FLAC file.
//!
//! Pattern: Value Object – plain data made by the reader; nothing here can be wrong in a way the reader did not check.

/// What the stream is, from STREAMINFO.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamFacts {
    /// Samples per second.
    pub sample_rate: u32,
    /// Channels, 1 to 8.
    pub channels: u8,
    /// Bits per sample, 4 to 32.
    pub bits_per_sample: u8,
    /// Samples per channel, when the file says it.
    pub total_samples: Option<u64>,
    /// The length in microseconds, when the rate and the sample count are known.
    pub duration_micros: Option<u64>,
    /// The MD5 of the unencoded audio, when the file says it.
    pub md5: Option<[u8; 16]>,
}

/// One tag of the Vorbis comment: the name in upper case ASCII, the value as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    /// The field name, folded to upper case (names are case-insensitive).
    pub name: String,
    /// The value.
    pub value: String,
}

/// One picture block: what it is, never its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PictureFacts {
    /// The picture type of the standard (0 other, 3 front cover, ...).
    pub kind: u32,
    /// The media type the block names.
    pub media_type: String,
    /// The description.
    pub description: String,
    /// Width in pixels (0 when unknown).
    pub width: u32,
    /// Height in pixels (0 when unknown).
    pub height: u32,
    /// The length of the picture data in bytes.
    pub data_len: u64,
}

/// The facts of a FLAC file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The stream.
    pub stream: StreamFacts,
    /// The vendor string of the encoder, when the file has a Vorbis comment.
    pub vendor: Option<String>,
    /// The tags, in file order.
    pub tags: Vec<Tag>,
    /// The pictures, in file order.
    pub pictures: Vec<PictureFacts>,
    /// Tags that were left out because they are not a `NAME=value` pair with a legal name (said, never dropped silently).
    pub left_out_tags: usize,
    /// Metadata blocks seen (all kinds).
    pub blocks: usize,
}
