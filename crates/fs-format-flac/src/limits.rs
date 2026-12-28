//! `Limits`: the bounds of one reading.
//!
//! Pattern: Value Object – plain numbers; a host may lower them and never raise them above [`Limits::CEILING`].

/// The bounds of one reading of a FLAC file. They are counted while reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The most bytes taken from the reader (the metadata is at the start; the audio frames are not read at all).
    pub bytes: u64,
    /// The most metadata blocks.
    pub blocks: usize,
    /// The most tags in the Vorbis comment.
    pub tags: usize,
    /// The longest tag (name and value together) and the longest vendor string, in bytes.
    pub tag_bytes: usize,
    /// The most pictures.
    pub pictures: usize,
}

impl Limits {
    /// The bounds nothing may raise.
    pub const CEILING: Self = Self {
        bytes: 64 * 1024 * 1024,
        blocks: 1024,
        tags: 4096,
        tag_bytes: 64 * 1024,
        pictures: 64,
    };

    /// The bounds used when the host says nothing: a normal file has a few blocks and a few dozen tags.
    pub const DEFAULT: Self = Self {
        bytes: 16 * 1024 * 1024,
        blocks: 64,
        tags: 512,
        tag_bytes: 8 * 1024,
        pictures: 8,
    };

    /// These bounds, each cut down to the ceiling.
    #[must_use]
    pub fn clamped(self) -> Self {
        let c = Self::CEILING;
        Self {
            bytes: self.bytes.min(c.bytes),
            blocks: self.blocks.min(c.blocks),
            tags: self.tags.min(c.tags),
            tag_bytes: self.tag_bytes.min(c.tag_bytes),
            pictures: self.pictures.min(c.pictures),
        }
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self::DEFAULT
    }
}
