//! `fs-format-flac`: the FLAC audio format (RFC 9639), read from a hostile file into FACTS: what the stream is (rate, channels, bit
//! depth, length), its tags (Vorbis comment) and what pictures it carries. The foreign decoder `flac-codec` is wrapped, never
//! changed; only `read.rs` names it. No storage, no playback, no signal processing.
//!
//! Pattern: Adapter + Guard – bytes in, a [`Reading`] out. Every bound is counted WHILE reading (a counted reader around the
//! foreign code, never the foreign crate's own limits), the caller can cancel, and a file that breaks a bound is refused with a
//! typed [`Refusal`], never cut silently.
//!
//! Not here (second slice): the decoded samples, the writer, the `Format` trait adapter (it lives in the family contract crate).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod limits;
mod read;
mod reading;
mod refusal;

pub use limits::Limits;
pub use read::read;
pub use reading::{PictureFacts, Reading, StreamFacts, Tag};
pub use refusal::{Bound, Refusal};
