use super::*;

fn gz(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = flate2::read::GzEncoder::new(bytes, flate2::Compression::default());
    encoder.read_to_end(&mut out).unwrap_or_default();
    out
}

/// RFC 1952: a gzip stream inflates within the cap, and one past it, cut short or with a wrong checksum is refused; its head is read whatever follows it.
#[test]
fn a_gzip_stream_inflates_within_the_cap_and_its_head_is_read_from_a_part_of_it() {
    let text = b"0123456789".repeat(1000);
    let packed = gz(&text);
    let limits = Limits { max_out: 10_000, ratio: None };
    let mut work = Work::default();
    assert_eq!(gzip(&packed, &limits, &mut work), Ok(text.clone()));
    assert_eq!(work.inflated, 10_000);
    assert_eq!(gzip(&packed, &Limits { max_out: 9_999, ratio: None }, &mut work), Err(InflateError::TooLarge { max: 9_999 }));
    let cut = packed.get(..packed.len() / 2).unwrap_or_default();
    assert_eq!(gzip(cut, &limits, &mut work), Err(InflateError::Damaged));
    let mut wrong = packed.clone();
    let at = wrong.len().saturating_sub(8);
    wrong.iter_mut().skip(at).take(1).for_each(|b| *b ^= 1);
    assert_eq!(gzip(&wrong, &limits, &mut work), Err(InflateError::Damaged), "a CRC-32 that is not the bytes'");
    assert_eq!(gzip(&[0x1F, 0x8B, 1, 2, 3], &limits, &mut work), Err(InflateError::Damaged));
    assert_eq!(gzip_head(&packed, 5), Ok(b"01234".to_vec()));
    assert_eq!(gzip_head(&packed, 20_000), Ok(text));
    let short = packed.get(..packed.len().saturating_sub(4)).unwrap_or_default();
    assert!(gzip_head(short, 20_000).is_ok_and(|head| head.starts_with(b"0123")), "cut before its end");
    assert_eq!(gzip_head(&[0x1F, 0x8B, 1, 2, 3], 5), Err(InflateError::Damaged));
    assert_eq!(gzip_head(&gz(b""), 5), Ok(Vec::new()));
}

#[test]
fn a_buffer_grows_by_doubling_and_never_past_the_cap_or_below_what_must_fit() {
    assert_eq!(grown(0, 10, 1000), 10);
    assert_eq!(grown(100, 101, 1000), 200);
    assert_eq!(grown(600, 601, 1000), 1000, "doubling would pass the cap");
    assert_eq!(grown(900, 1000, 1000), 1000);
    assert_eq!(grown(10, 50, 20), 50, "what must fit wins over a cap that is less (the cap is checked before the chunk is kept)");
    assert_eq!(grown(usize::MAX, usize::MAX, usize::MAX), usize::MAX);
    assert_eq!(grown(usize::MAX / 2 + 1, 5, usize::MAX), usize::MAX);
    for capacity in [0usize, 1, 7, 1 << 20, usize::MAX] {
        for need in [0usize, 1, 100, usize::MAX] {
            for ceiling in [0usize, 100, usize::MAX] {
                let g = grown(capacity, need, ceiling);
                assert!(g >= need && g <= need.max(ceiling), "{capacity} {need} {ceiling}: {g}");
            }
        }
    }
}
