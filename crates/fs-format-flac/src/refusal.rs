//! `Refusal`: why a file is not read.
//!
//! Pattern: Value Object – plain codes, no sentences (texts are text objects).

/// The bound a file broke.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Bound {
    /// More bytes than [`crate::Limits::bytes`].
    Bytes,
    /// More metadata blocks than [`crate::Limits::blocks`].
    Blocks,
    /// More tags than [`crate::Limits::tags`].
    Tags,
    /// A tag or the vendor string longer than [`crate::Limits::tag_bytes`].
    TagBytes,
    /// More pictures than [`crate::Limits::pictures`].
    Pictures,
}

/// Why a file is not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Refusal {
    /// The file does not start with `fLaC`.
    NotFlac,
    /// The first block is not STREAMINFO, or the file ends before it.
    NoStreamInfo,
    /// A bound was broken.
    Over(Bound),
    /// The caller cancelled.
    Stopped,
    /// The metadata is damaged (a block that does not hold what its header says, a text that is not UTF-8, a block that must be
    /// once and is twice).
    Damaged,
    /// The reader failed.
    Unreadable,
}

impl Refusal {
    /// The code word (the name of the variant).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::NotFlac => "NotFlac",
            Self::NoStreamInfo => "NoStreamInfo",
            Self::Over(_) => "Over",
            Self::Stopped => "Stopped",
            Self::Damaged => "Damaged",
            Self::Unreadable => "Unreadable",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for Refusal {}
