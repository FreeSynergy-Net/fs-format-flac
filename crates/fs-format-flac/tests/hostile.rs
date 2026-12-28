//! The reader against hostile and broken files: every row builds its bytes by hand (no sample file is committed).

use fs_format_flac::{Bound, Limits, Refusal, read};

fn header(last: bool, kind: u8, len: usize) -> Vec<u8> {
    let len = u32::try_from(len).expect("a small block");
    let mut out = vec![(u8::from(last) << 7) | kind];
    out.extend_from_slice(&len.to_be_bytes()[1..]);
    out
}

fn streaminfo(rate: u64, channels: u64, bits: u64, total: u64, last: bool) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(&4096_u16.to_be_bytes());
    body.extend_from_slice(&4096_u16.to_be_bytes());
    body.extend_from_slice(&[0, 0, 0]);
    body.extend_from_slice(&[0, 0, 0]);
    let packed = (rate << 44) | ((channels - 1) << 41) | ((bits - 1) << 36) | total;
    body.extend_from_slice(&packed.to_be_bytes());
    body.extend_from_slice(&[7; 16]);
    let mut out = header(last, 0, body.len());
    out.extend(body);
    out
}

fn vorbis(vendor: &str, fields: &[&str], last: bool) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(&u32::try_from(vendor.len()).unwrap().to_le_bytes());
    body.extend_from_slice(vendor.as_bytes());
    body.extend_from_slice(&u32::try_from(fields.len()).unwrap().to_le_bytes());
    for f in fields {
        body.extend_from_slice(&u32::try_from(f.len()).unwrap().to_le_bytes());
        body.extend_from_slice(f.as_bytes());
    }
    let mut out = header(last, 4, body.len());
    out.extend(body);
    out
}

fn picture(data_len: usize, last: bool) -> Vec<u8> {
    let mut body = Vec::new();
    let be = |v: u32| v.to_be_bytes();
    body.extend_from_slice(&be(3));
    body.extend_from_slice(&be(10));
    body.extend_from_slice(b"image/jpeg");
    body.extend_from_slice(&be(5));
    body.extend_from_slice(b"cover");
    for v in [600, 400, 24, 0] {
        body.extend_from_slice(&be(v));
    }
    body.extend_from_slice(&be(u32::try_from(data_len).unwrap()));
    body.extend(std::iter::repeat_n(1_u8, data_len));
    let mut out = header(last, 6, body.len());
    out.extend(body);
    out
}

fn padding(len: usize, last: bool) -> Vec<u8> {
    let mut out = header(last, 1, len);
    out.extend(std::iter::repeat_n(0_u8, len));
    out
}

fn file(blocks: &[Vec<u8>]) -> Vec<u8> {
    let mut out = b"fLaC".to_vec();
    for b in blocks {
        out.extend_from_slice(b);
    }
    out
}

fn good() -> Vec<u8> {
    file(&[
        streaminfo(44_100, 2, 16, 441_000, false),
        vorbis(
            "enc 1.0",
            &["title=Song", "Artist=Ada", "broken", "=empty"],
            false,
        ),
        picture(100, true),
    ])
}

fn run(bytes: &[u8], limits: &Limits) -> Result<fs_format_flac::Reading, Refusal> {
    read(bytes, limits, &|| false)
}

#[test]
fn a_minimal_file_gives_its_facts() {
    let r = run(&good(), &Limits::DEFAULT).expect("a good file");
    assert_eq!(r.stream.sample_rate, 44_100);
    assert_eq!(r.stream.channels, 2);
    assert_eq!(r.stream.bits_per_sample, 16);
    assert_eq!(r.stream.total_samples, Some(441_000));
    assert_eq!(r.stream.duration_micros, Some(10_000_000));
    assert_eq!(r.vendor.as_deref(), Some("enc 1.0"));
    let names: Vec<_> = r
        .tags
        .iter()
        .map(|t| (t.name.as_str(), t.value.as_str()))
        .collect();
    assert_eq!(names, [("TITLE", "Song"), ("ARTIST", "Ada")]);
    assert_eq!(
        r.left_out_tags, 2,
        "a tag without a pair and one without a name are said, not hidden"
    );
    assert_eq!(r.pictures.len(), 1);
    assert_eq!(r.pictures[0].data_len, 100);
    assert_eq!(r.pictures[0].kind, 3);
}

#[test]
fn what_is_not_flac_is_refused() {
    assert_eq!(run(b"", &Limits::DEFAULT).unwrap_err(), Refusal::NotFlac);
    assert_eq!(
        run(b"RIFF....WAVE", &Limits::DEFAULT).unwrap_err(),
        Refusal::NotFlac
    );
    assert_eq!(run(b"fL", &Limits::DEFAULT).unwrap_err(), Refusal::NotFlac);
}

#[test]
fn the_streaminfo_must_come_first() {
    let bytes = file(&[vorbis("v", &[], true)]);
    assert_eq!(
        run(&bytes, &Limits::DEFAULT).unwrap_err(),
        Refusal::NoStreamInfo
    );
}

#[test]
fn the_byte_bound_stops_the_reading() {
    let limits = Limits {
        bytes: 100,
        ..Limits::DEFAULT
    };
    assert_eq!(
        run(&good(), &limits).unwrap_err(),
        Refusal::Over(Bound::Bytes)
    );
}

#[test]
fn too_many_blocks_are_refused() {
    let mut blocks = vec![streaminfo(48_000, 1, 16, 0, false)];
    blocks.extend((0..200).map(|_| padding(1, false)));
    blocks.push(padding(1, true));
    let limits = Limits {
        blocks: 10,
        ..Limits::DEFAULT
    };
    assert_eq!(
        run(&file(&blocks), &limits).unwrap_err(),
        Refusal::Over(Bound::Blocks)
    );
}

#[test]
fn too_many_tags_and_a_too_long_tag_are_refused() {
    let many: Vec<String> = (0..20).map(|i| format!("a{i}=b")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let bytes = file(&[
        streaminfo(48_000, 1, 16, 1, false),
        vorbis("v", &many, true),
    ]);
    let limits = Limits {
        tags: 5,
        ..Limits::DEFAULT
    };
    assert_eq!(
        run(&bytes, &limits).unwrap_err(),
        Refusal::Over(Bound::Tags)
    );
    let long = format!("x={}", "y".repeat(500));
    let bytes = file(&[
        streaminfo(48_000, 1, 16, 1, false),
        vorbis("v", &[&long], true),
    ]);
    let limits = Limits {
        tag_bytes: 100,
        ..Limits::DEFAULT
    };
    assert_eq!(
        run(&bytes, &limits).unwrap_err(),
        Refusal::Over(Bound::TagBytes)
    );
}

#[test]
fn too_many_pictures_are_refused() {
    let mut blocks = vec![streaminfo(48_000, 1, 16, 1, false)];
    blocks.extend((0..5).map(|_| picture(1, false)));
    blocks.push(padding(0, true));
    let limits = Limits {
        pictures: 3,
        ..Limits::DEFAULT
    };
    assert_eq!(
        run(&file(&blocks), &limits).unwrap_err(),
        Refusal::Over(Bound::Pictures)
    );
}

#[test]
fn the_caller_can_cancel() {
    assert_eq!(
        read(&good()[..], &Limits::DEFAULT, &|| true).unwrap_err(),
        Refusal::Stopped
    );
}

#[test]
fn a_limit_above_the_ceiling_is_cut_down() {
    let huge = Limits {
        bytes: u64::MAX,
        blocks: usize::MAX,
        tags: usize::MAX,
        tag_bytes: usize::MAX,
        pictures: usize::MAX,
    };
    assert_eq!(huge.clamped(), Limits::CEILING);
}

#[test]
fn a_second_vorbis_comment_is_damage() {
    let bytes = file(&[
        streaminfo(48_000, 1, 16, 1, false),
        vorbis("a", &[], false),
        vorbis("b", &[], true),
    ]);
    assert_eq!(run(&bytes, &Limits::DEFAULT).unwrap_err(), Refusal::Damaged);
}

#[test]
fn no_cut_and_no_flipped_byte_panics() {
    let bytes = good();
    for cut in 0..bytes.len() {
        let _ = run(&bytes[..cut], &Limits::DEFAULT);
    }
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    for _ in 0..2000 {
        let mut copy = bytes.clone();
        for _ in 0..3 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let at = usize::try_from(state >> 33).unwrap() % copy.len();
            copy[at] ^= u8::try_from((state >> 8) & 0xFF).unwrap() | 1;
        }
        let _ = run(&copy, &Limits::DEFAULT);
    }
}

#[test]
fn a_block_that_claims_more_than_it_holds_is_refused() {
    let mut bytes = file(&[streaminfo(48_000, 1, 16, 1, false)]);
    bytes.extend_from_slice(&header(true, 4, 5_000_000));
    bytes.extend_from_slice(b"short");
    let err = run(&bytes, &Limits::DEFAULT).unwrap_err();
    assert!(
        matches!(
            err,
            Refusal::Unreadable | Refusal::Damaged | Refusal::Over(_)
        ),
        "{err:?}"
    );
}
