# Open work – fs-format-flac

- [ ] 28.12. First push after the repo exists (the repo exists since 28.12.): the CI heads need the registry crates by sha only once `fs-format` is a dependency; this slice has none, so a plain branch run decides.
- [ ] 28.12. The tests of this head were NOT run locally (build-slot allows `cargo check -p` only): CI decides; fix what it finds.
- [ ] 28.12. Second slice: the decoded samples as a bounded iterator (decoded size counted while decoding, a ratio cap), for the module `sounds`.
- [ ] 28.12. The writer (design of the audio format cut: pure Rust first; `flac-codec` or `flacenc`, chosen by a quality and speed row); "keep FLAC by our rule": the stored content is never rewritten by a read.
- [ ] 28.12. The format sheet `formats.toml` (media type `audio/flac`, ending `flac`, magic `fLaC` at offset 0, standard RFC 9639, `loses` words) and `metainfo.xml`; the `Format` trait adapter when the trait lives in `fs-format`.
- [ ] 28.12. Pictures: the facts carry the data length only; byte ranges (offset and length in the file) need the foreign reader to report offsets: ask upstream or count the offsets here with the counted reader.
- [ ] 28.12. Memory: claimed before, withdrawn after review: the foreign block reader wraps the reader in a size-limited reader and reads in small chunks (bitstream-io `read_to_vec`, 4 KiB), so a header that claims 16 MiB over a few bytes allocates about 4 KiB. Prove it with a row that uses a counting allocator (as in the deb package) before the first tag.
- [ ] 28.12. Wasm: `cargo check --target wasm32-unknown-unknown` and the line in the wasm crate list of the release tool.
- [ ] 28.12. The security review of a hostile-input reader (class security) before the first tag; real files (a small corpus made with our own encoder) and a fuzz seed set.
