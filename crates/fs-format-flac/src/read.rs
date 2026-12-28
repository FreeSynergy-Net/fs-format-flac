//! `read`: a FLAC file to its facts. The only file that names the foreign decoder (`flac-codec`).
//!
//! Pattern: Adapter + Guard – the foreign block reader runs behind a counted reader; the caller's `stop` is asked on every read.

use std::cell::Cell;
use std::io::{self, Read};
use std::rc::Rc;

use flac_codec::Error as Foreign;
use flac_codec::metadata::{Block, read_blocks};

use crate::{Bound, Limits, PictureFacts, Reading, Refusal, StreamFacts, Tag};

/// Why the counted reader stopped the foreign code.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Trip {
    Idle,
    Bytes,
    Stopped,
}

/// A reader that ends at the byte bound, asks `stop` on every read and remembers why it stopped.
struct Counted<'a, R> {
    inner: R,
    left: u64,
    taken: u64,
    stop: &'a dyn Fn() -> bool,
    trip: Rc<Cell<Trip>>,
}

impl<R: Read> Read for Counted<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if (self.stop)() {
            self.trip.set(Trip::Stopped);
            return Err(io::Error::other("stopped"));
        }
        if self.left == 0 {
            // one more byte means the file is over the bound; an exact end is fine
            let mut one = [0_u8; 1];
            if self.inner.read(&mut one)? == 0 {
                return Ok(0);
            }
            self.trip.set(Trip::Bytes);
            return Err(io::Error::other("bytes"));
        }
        let room = usize::try_from(self.left)
            .unwrap_or(usize::MAX)
            .min(buf.len());
        let n = self.inner.read(&mut buf[..room])?;
        self.left -= n as u64;
        self.taken += n as u64;
        Ok(n)
    }
}

/// The name of a tag: printable ASCII 0x20 to 0x7D without `=`, at least one byte (RFC 9639, Vorbis comment).
fn legal_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| (0x20..=0x7D).contains(&b) && b != b'=')
}

fn over(bound: Bound) -> Refusal {
    Refusal::Over(bound)
}

/// Reads the facts of a FLAC file from `reader`: STREAMINFO, the Vorbis comment and the picture blocks. The audio frames are not
/// read. Everything is bounded by `limits` (cut to [`Limits::CEILING`]); `stop` is asked on every read and a `true` ends the
/// reading with [`Refusal::Stopped`].
///
/// # Errors
/// A [`Refusal`]: not FLAC, no STREAMINFO first, a bound broken, cancelled, damaged metadata or a failing reader.
pub fn read<R: Read>(
    reader: R,
    limits: &Limits,
    stop: &dyn Fn() -> bool,
) -> Result<Reading, Refusal> {
    let limits = limits.clamped();
    let trip = Rc::new(Cell::new(Trip::Idle));
    let counted = Counted {
        inner: reader,
        left: limits.bytes,
        taken: 0,
        stop,
        trip: Rc::clone(&trip),
    };
    let mut stream = None;
    let mut vendor = None;
    let mut tags = Vec::new();
    let mut pictures = Vec::new();
    let mut left_out_tags = 0_usize;
    let mut blocks = 0_usize;
    for next in read_blocks(counted) {
        let block = next.map_err(|e| map(&e, &trip, blocks))?;
        blocks += 1;
        if blocks > limits.blocks {
            return Err(over(Bound::Blocks));
        }
        if stop() {
            return Err(Refusal::Stopped);
        }
        match block {
            Block::Streaminfo(info) => {
                stream = Some(StreamFacts {
                    sample_rate: info.sample_rate,
                    channels: info.channels.get(),
                    bits_per_sample: u8::try_from(u32::from(info.bits_per_sample))
                        .map_err(|_| Refusal::Damaged)?,
                    total_samples: info.total_samples.map(std::num::NonZero::get),
                    duration_micros: duration(
                        info.sample_rate,
                        info.total_samples.map(std::num::NonZero::get),
                    ),
                    md5: info.md5,
                });
            }
            Block::VorbisComment(comment) => {
                if comment.vendor_string.len() > limits.tag_bytes {
                    return Err(over(Bound::TagBytes));
                }
                if comment.fields.len() > limits.tags {
                    return Err(over(Bound::Tags));
                }
                vendor = Some(comment.vendor_string);
                for field in comment.fields {
                    if field.len() > limits.tag_bytes {
                        return Err(over(Bound::TagBytes));
                    }
                    match field.split_once('=') {
                        Some((name, value)) if legal_name(name) => tags.push(Tag {
                            name: name.to_ascii_uppercase(),
                            value: value.to_owned(),
                        }),
                        _ => left_out_tags += 1,
                    }
                }
            }
            Block::Picture(picture) => {
                if pictures.len() >= limits.pictures {
                    return Err(over(Bound::Pictures));
                }
                pictures.push(PictureFacts {
                    kind: picture.picture_type as u32,
                    media_type: picture.media_type,
                    description: picture.description,
                    width: picture.width,
                    height: picture.height,
                    data_len: picture.data.len() as u64,
                });
            }
            _ => {}
        }
    }
    let stream = stream.ok_or(Refusal::NoStreamInfo)?;
    Ok(Reading {
        stream,
        vendor,
        tags,
        pictures,
        left_out_tags,
        blocks,
    })
}

/// Microseconds for a sample count at a rate; `None` when either is unknown or zero.
fn duration(rate: u32, samples: Option<u64>) -> Option<u64> {
    let samples = samples?;
    if rate == 0 {
        return None;
    }
    u64::try_from(u128::from(samples) * 1_000_000 / u128::from(rate)).ok()
}

/// A foreign error as a refusal; the counted reader's reason wins over the foreign text.
fn map(error: &Foreign, trip: &Cell<Trip>, blocks: usize) -> Refusal {
    match trip.get() {
        Trip::Bytes => return over(Bound::Bytes),
        Trip::Stopped => return Refusal::Stopped,
        Trip::Idle => {}
    }
    match error {
        Foreign::MissingFlacTag => Refusal::NotFlac,
        Foreign::MissingStreaminfo => Refusal::NoStreamInfo,
        Foreign::Io(e) if e.kind() == io::ErrorKind::UnexpectedEof && blocks == 0 => {
            Refusal::NotFlac
        }
        Foreign::Io(_) => Refusal::Unreadable,
        _ => Refusal::Damaged,
    }
}
