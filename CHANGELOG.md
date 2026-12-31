# Changelog

Version = tag.

## Unreleased

- (AI help, Claude Sonnet 5.5) The registry index is the sparse index of the Repository (R5): config, lock and CI patch name it; no code change.

## 0.1.0

- Added (AI-written, Claude Sonnet 5.5): `read(reader, &Limits, stop) -> Result<Reading, Refusal>`: STREAMINFO facts (rate, channels, bits, samples, duration in microseconds, MD5), the Vorbis comment (vendor, tags with upper-case names; a tag that is no `NAME=value` pair with a legal name is counted in `left_out_tags`), the picture blocks as facts (type, media type, description, size, data length).
- Bounds counted while reading, all cut to `Limits::CEILING`: bytes, blocks, tags, tag bytes, pictures; the caller's `stop` is asked on every read. A broken bound is a typed refusal, never a silent cut.
- Decoder (one per package): `flac-codec` 1.3.3, pure Rust, MIT OR Apache-2.0, chosen for the metadata block reader; `claxon` and `symphonia-bundle-flac` are not dependencies. The hostile rows (`tests/hostile.rs`) decide a change of decoder.
