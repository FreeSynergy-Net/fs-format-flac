# fs-format-flac

The FLAC audio format (RFC 9639) as a FreeSynergy format package: the FACTS of a hostile file (stream rate, channels, bit depth,
length, MD5; the Vorbis comment tags; the picture blocks, never their bytes), read with bounds that are counted while reading.
The foreign decoder `flac-codec` is wrapped unchanged, in one file (`read.rs`). The audio frames are not read in this slice.

```rust
use fs_format_flac::{Limits, read};

let file = std::fs::File::open("song.flac")?;
let reading = read(file, &Limits::DEFAULT, &|| false)?;
println!("{} Hz, {} channels", reading.stream.sample_rate, reading.stream.channels);
```

Not here: decoded samples (second slice, a bounded iterator for the module `sounds`), the writer, signal processing, playback.
The `Format` trait adapter is a thin layer over `read` once the trait lives in the family contract crate `fs-format`.

Written with the help of an AI assistant (Claude); reviewed by the maintainers.

Licence: MIT OR Apache-2.0.
