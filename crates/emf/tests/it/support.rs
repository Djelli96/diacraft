//! Helpers: a writer of an area, the records of a file, and the reader's picture.

use diacraft_emf::{EmfArea, EmfOptions, EmfTarget};
use diacraft_metafile::{Detail, Picture};
use kurbo::{BezPath, Cap, Join, Stroke};

/// A writer of an area `w` by `h` inches, of the GDI records alone (`dual` off): the vectors.
pub fn target(w: f64, h: f64) -> EmfTarget {
    EmfTarget::new(&EmfArea { left: 0.0, bottom: 0.0, right: w, top: h }, &EmfOptions { dual: false, ..EmfOptions::default() }).unwrap()
}

/// A writer of an area `w` by `h` inches whose file is EMF+ Dual (`dual` on, the default): the vectors.
pub fn target_dual(w: f64, h: f64) -> EmfTarget {
    EmfTarget::new(&EmfArea { left: 0.0, bottom: 0.0, right: w, top: h }, &EmfOptions::default()).unwrap()
}

/// A record that does not advance past its header is refused, not walked for ever.
#[test]
#[should_panic(expected = "does not advance past its 8-byte header")]
fn gdi_half_refuses_a_record_that_does_not_advance() {
    let _ = gdi_half(&[0u8; 8]);
}

/// The GDI half of a Dual file: the same bytes with every comment that carries EMF+ records dropped, and the header's `Bytes` and `Records`
/// mended. A reader without EMF+ draws what this reads to.
pub fn gdi_half(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut kept = 0u32;
    let mut at = 0;
    while at < bytes.len() {
        let ty = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        let size = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().unwrap()) as usize;
        assert!(size >= 8, "record {ty} at {at}: size {size} does not advance past its 8-byte header");
        let end = at.checked_add(size);
        assert!(end.is_some_and(|end| end <= bytes.len()), "record {ty} at {at}: size {size} ends past the file's {} bytes", bytes.len());
        let end = end.unwrap_or(bytes.len());
        let plus = ty == 70 && size >= 16 && u32::from_le_bytes(bytes[at + 12..at + 16].try_into().unwrap()) == 0x2B46_4D45;
        if !plus {
            out.extend_from_slice(&bytes[at..end]);
            kept += 1;
        }
        at = end;
    }
    let len = out.len() as u32;
    out[48..52].copy_from_slice(&len.to_le_bytes());
    out[52..56].copy_from_slice(&kept.to_le_bytes());
    out
}

/// One record: its type and its bytes after the type and size.
#[derive(Clone, Debug, PartialEq)]
pub struct Rec {
    pub ty: u32,
    pub body: Vec<u8>,
}

impl Rec {
    /// The body as 32-bit words.
    pub fn words(&self) -> Vec<u32> {
        self.body.as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect()
    }

    pub fn i32_at(&self, at: usize) -> i32 {
        i32::from_le_bytes(self.body[at..at + 4].try_into().unwrap())
    }

    pub fn u32_at(&self, at: usize) -> u32 {
        u32::from_le_bytes(self.body[at..at + 4].try_into().unwrap())
    }
}

/// The records of a file, each checked to be whole words long and within the file.
pub fn records(bytes: &[u8]) -> Vec<Rec> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let ty = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        let size = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().unwrap()) as usize;
        assert!(size >= 8 && size.is_multiple_of(4), "record {ty} of {size} bytes at {at}");
        out.push(Rec { ty, body: bytes[at + 8..at + size].to_vec() });
        at += size;
    }
    assert_eq!(at, bytes.len());
    out
}

/// A record whose fields are all 32-bit words: its type and the words, negative ones as `i32`.
#[macro_export]
macro_rules! r {
    ($ty:expr) => { ($ty as u32, Vec::<u32>::new()) };
    ($ty:expr; $($w:expr),* $(,)?) => { ($ty as u32, vec![$(($w) as i64 as i32 as u32),*]) };
}

/// The records after the header and the prologue, as types and words.
pub fn body(bytes: &[u8]) -> Vec<(u32, Vec<u32>)> {
    records(bytes).iter().skip(9).map(|r| (r.ty, r.words())).collect()
}

/// A points record of the 16-bit forms (`EMR_POLYGON16`, `EMR_POLYLINE16`, `EMR_POLYBEZIER16`): its type and the words of its body (a box, a
/// count, then a point a word).
pub fn pts16(ty: u32, bbox: [i32; 4], pts: &[[i32; 2]]) -> (u32, Vec<u32>) {
    let mut words = vec![bbox[0] as u32, bbox[1] as u32, bbox[2] as u32, bbox[3] as u32, pts.len() as u32];
    for p in pts {
        words.push(u32::from(p[0] as u16) | (u32::from(p[1] as u16) << 16));
    }
    (ty, words)
}

/// An `EMR_POLYPOLYGON16` (91) of a line's outline: its type and the words of its body (a box, the number of figures, the number
/// of points, each figure's count, then a point a word).
pub fn polypoly16(bbox: [i32; 4], figures: &[&[[i32; 2]]]) -> (u32, Vec<u32>) {
    let total: usize = figures.iter().map(|f| f.len()).sum();
    let mut words = vec![bbox[0] as u32, bbox[1] as u32, bbox[2] as u32, bbox[3] as u32, figures.len() as u32, total as u32];
    words.extend(figures.iter().map(|f| f.len() as u32));
    for p in figures.iter().flat_map(|f| f.iter()) {
        words.push(u32::from(p[0] as u16) | (u32::from(p[1] as u16) << 16));
    }
    (91, words)
}

/// The figures of the outline records of a file, each a list of points in twips: every `EMR_POLYGON16` (86), `EMR_POLYGON` (3),
/// `EMR_POLYPOLYGON16` (91) and `EMR_POLYPOLYGON` (8), in the order written.
pub fn outline_figures(bytes: &[u8]) -> Vec<Vec<[i32; 2]>> {
    let mut out = Vec::new();
    for r in records(bytes) {
        let wide = matches!(r.ty, 3 | 8);
        let point = |at: usize| -> [i32; 2] {
            if wide {
                [r.i32_at(at), r.i32_at(at + 4)]
            } else {
                [i32::from(i16::from_le_bytes([r.body[at], r.body[at + 1]])), i32::from(i16::from_le_bytes([r.body[at + 2], r.body[at + 3]]))]
            }
        };
        let step = if wide { 8 } else { 4 };
        match r.ty {
            3 | 86 => {
                let n = r.u32_at(16) as usize;
                out.push((0..n).map(|k| point(20 + step * k)).collect());
            }
            8 | 91 => {
                let (figures, total) = (r.u32_at(16) as usize, r.u32_at(20) as usize);
                assert_eq!(r.body.len(), 24 + 4 * figures + step * total, "the record's size: 32 + 4 × figures + {step} × points");
                let mut at = 24 + 4 * figures;
                let mut sum = 0;
                for f in 0..figures {
                    let n = r.u32_at(24 + 4 * f) as usize;
                    out.push((0..n).map(|k| point(at + step * k)).collect());
                    at += step * n;
                    sum += n;
                }
                assert_eq!(sum, total, "the counts add up to the points");
            }
            _ => {}
        }
    }
    out
}

/// Twice the signed area of a figure of whole twips, positive when it runs clockwise on the page (y down).
pub fn area2(figure: &[[i32; 2]]) -> i64 {
    (0..figure.len())
        .map(|i| {
            let (a, b) = (figure[i], figure[(i + 1) % figure.len()]);
            i64::from(a[0]) * i64::from(b[1]) - i64::from(b[0]) * i64::from(a[1])
        })
        .sum()
}

/// The fixed bytes of an outline, held of every figure written: no point equal to the one before it (round the figure) and none
/// on the line through its two neighbours, at least 3 points, its start the point of least y and of least x among those; the figures in the
/// order of their first points; the largest wound clockwise on the page.
pub fn check_fixed_bytes(figures: &[Vec<[i32; 2]>]) {
    for f in figures {
        let n = f.len();
        assert!(n >= 3, "a figure of {n} points: {f:?}");
        for i in 0..n {
            let (a, b, c) = (f[(i + n - 1) % n], f[i], f[(i + 1) % n]);
            assert_ne!(a, b, "a repeated point: {f:?}");
            let cross = i64::from(b[0] - a[0]) * i64::from(c[1] - b[1]) - i64::from(b[1] - a[1]) * i64::from(c[0] - b[0]);
            assert_ne!(cross, 0, "a point on the line through its neighbours, {b:?}: {f:?}");
        }
        let least = f.iter().min_by_key(|p| (p[1], p[0])).unwrap();
        assert_eq!(&f[0], least, "the start is the point of least y, then x: {f:?}");
    }
    let firsts: Vec<(i32, i32)> = figures.iter().map(|f| (f[0][1], f[0][0])).collect();
    assert!(firsts.windows(2).all(|w| w[0] <= w[1]), "the figures in the order of their first points: {firsts:?}");
    if let Some(big) = figures.iter().max_by_key(|f| area2(f).abs()) {
        assert!(area2(big) > 0, "the largest figure runs clockwise on the page: {big:?}");
    }
}

/// The end: the clean-up of the given live slots (pen, brush, font in that order) and `EMR_EOF`.
pub fn end(pen: Option<u32>, brush: Option<u32>, font: Option<u32>) -> Vec<(u32, Vec<u32>)> {
    let mut v = Vec::new();
    if let Some(s) = pen {
        v.push(r!(37; 0x8000_0008u32));
        v.push(r!(40; s));
    }
    if let Some(s) = brush {
        v.push(r!(37; 0x8000_0005u32));
        v.push(r!(40; s));
    }
    if let Some(s) = font {
        v.push(r!(37; 0x8000_000Eu32));
        v.push(r!(40; s));
    }
    v.push(r!(14; 0, 16, 20));
    v
}

/// The header's and the prologue's records for `w` by `h` pixels, and the file's length and record count.
pub fn check_head(bytes: &[u8], w: i32, h: i32) {
    let recs = records(bytes);
    let head = &recs[0];
    assert_eq!(head.ty, 1);
    assert_eq!(head.body.len(), 100, "the 108-byte header");
    let words = head.words();
    let i = |k: usize| words[k] as i32;
    assert_eq!([i(0), i(1), i(2), i(3)], [0, 0, w - 1, h - 1], "Bounds");
    let frame = |px: i32| ((f64::from(px) * 2540.0 / 96.0).round()) as i32;
    assert_eq!([i(4), i(5), i(6), i(7)], [0, 0, frame(w), frame(h)], "Frame");
    assert_eq!(words[8], 0x464D_4520);
    assert_eq!(words[9], 0x0001_0000);
    assert_eq!(words[10] as usize, bytes.len(), "Bytes");
    assert_eq!(words[11] as usize, recs.len(), "Records");
    assert_eq!(words[12], 7, "Handles 7, Reserved 0");
    assert_eq!(&words[13..16], &[0, 0, 0]);
    assert_eq!(&words[16..20], &[1920, 1440, 508, 381]);
    assert_eq!(&words[20..23], &[0, 0, 0]);
    assert_eq!(&words[23..25], &[508_000, 381_000]);
    let prologue: Vec<(u32, Vec<u32>)> = recs[1..9].iter().map(|r| (r.ty, r.words())).collect();
    assert_eq!(prologue, vec![r!(17; 8), r!(9; 15 * w, 15 * h), r!(10; 0, 0), r!(11; w, h), r!(12; 0, 0), r!(18; 1), r!(22; 0x18), r!(21; 3),]);
}

/// The reader's picture of the bytes, which must have read every record (nothing skipped, cut short or capped).
pub fn read(bytes: &[u8]) -> Picture {
    let pic = diacraft_metafile::parse(bytes).expect("the reader takes the file");
    for d in [Detail::RecordSkipped, Detail::CutShort, Detail::CapReached, Detail::BitmapUndecodable] {
        assert_eq!(pic.report.count(d), 0, "{d:?}: {:?}", pic.report.entries());
    }
    pic
}

pub fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

/// A path of straight segments through the points, closed if asked.
pub fn poly(points: &[(f64, f64)], closed: bool) -> BezPath {
    let mut p = BezPath::new();
    for (i, q) in points.iter().enumerate() {
        if i == 0 {
            p.move_to(*q);
        } else {
            p.line_to(*q);
        }
    }
    if closed {
        p.close_path();
    }
    p
}

/// A solid line `pt` points wide.
pub fn line(pt: f64, cap: Cap, join: Join) -> Stroke {
    Stroke::new(pt / 72.0).with_caps(cap).with_join(join).with_miter_limit(3.0)
}
