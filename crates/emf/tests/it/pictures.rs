//! Pictures.

use std::sync::Arc;

use diacraft_metafile::{Drawn, Image};
use diacraft_render::{Pixmap, Target};
use kurbo::Affine;

use crate::r;
use crate::support::{body, read, records, target};

/// A picture of `w` by `h` pixels from premultiplied RGBA bytes.
fn pixmap(w: u16, h: u16, rgba: &[u8]) -> Arc<Pixmap> {
    let mut p = Pixmap::new(w, h);
    p.data_as_u8_slice_mut().copy_from_slice(rgba);
    Arc::new(p)
}

/// The place that puts a picture's pixels on (0.25, 0.25) to (0.75, 0.5) inches, its top row at the top.
fn v7_place(w: f64, h: f64) -> Affine {
    Affine::new([0.5 / w, 0.0, 0.0, -0.25 / h, 0.25, 0.5])
}

/// A picture with a see-through pixel is `EMR_ALPHABLEND` of 32 premultiplied bits.
#[test]
fn v7_a_see_through_picture_is_blended() {
    let mut t = target(1.0, 1.0);
    t.image(&pixmap(2, 1, &[255, 0, 0, 255, 0, 0, 128, 128]), v7_place(2.0, 1.0));
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (11, 396));
    let recs = records(&bytes);
    let b = &recs[9];
    assert_eq!(b.ty, 114);
    let w = b.words();
    assert_eq!(&w[4..8], &[360, 720, 720, 360], "destination");
    assert_eq!(&b.body[32..36], &[0, 0, 0xFF, 0x01]);
    assert_eq!(&w[17..25], &[0, 0, 108, 40, 148, 8, 2, 1]);
    assert_eq!(&b.body[112..116], &[1, 0, 32, 0], "1 plane, 32 bits");
    assert_eq!(&b.body[140..148], &[0x00, 0x00, 0xFF, 0xFF, 0x80, 0x00, 0x00, 0x80]);
    assert_eq!(body(&bytes)[1..], [r!(14; 0, 16, 20)]);

    let pic = read(&bytes);
    let Drawn::Bitmap(bm) = &pic.items[0].drawn else { panic!("a bitmap") };
    let Image::Rgba { data, width, height } = &bm.image else { panic!("pixels") };
    assert_eq!((*width, *height), (2, 1));
    assert_eq!(data.as_slice(), &[255, 0, 0, 255, 0, 0, 255, 128], "straight colours");
    assert_eq!(bm.quad, [[24.0, 48.0], [72.0, 48.0], [24.0, 72.0]]);
}

/// An opaque picture is `EMR_STRETCHDIBITS` of 24 bits, rows padded to 4 bytes.
#[test]
fn v7_an_opaque_picture_is_stretched_bits() {
    let mut t = target(1.0, 1.0);
    t.image(&pixmap(2, 1, &[255, 0, 0, 255, 0, 0, 255, 255]), v7_place(2.0, 1.0));
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (11, 368));
    let recs = records(&bytes);
    let b = &recs[9];
    assert_eq!(b.ty, 81);
    let w = b.words();
    assert_eq!(&w[4..18], &[360, 720, 0, 0, 2, 1, 80, 40, 120, 8, 0, 0x00CC_0020, 720, 360]);
    assert_eq!(&b.body[84..88], &[1, 0, 24, 0]);
    assert_eq!(&b.body[112..120], &[0x00, 0x00, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00]);
    let pic = read(&bytes);
    let Drawn::Bitmap(bm) = &pic.items[0].drawn else { panic!("a bitmap") };
    let Image::Rgba { data, .. } = &bm.image else { panic!("pixels") };
    assert_eq!(data.as_slice(), &[255, 0, 0, 255, 0, 0, 255, 255]);
    assert_eq!(bm.quad, [[24.0, 48.0], [72.0, 48.0], [24.0, 72.0]]);
}

/// A bitmap is bottom-up, so a picture red above blue starts with the blue row.
#[test]
fn v7_rows_start_at_the_bottom() {
    let mut t = target(1.0, 1.0);
    t.image(&pixmap(1, 2, &[255, 0, 0, 255, 0, 0, 255, 255]), v7_place(1.0, 2.0));
    let bytes = t.finish().unwrap();
    let recs = records(&bytes);
    assert_eq!(&recs[9].body[112..115], &[0xFF, 0x00, 0x00], "blue first");
    let pic = read(&bytes);
    let Drawn::Bitmap(bm) = &pic.items[0].drawn else { panic!("a bitmap") };
    let Image::Rgba { data, .. } = &bm.image else { panic!("pixels") };
    assert_eq!(data.as_slice(), &[255, 0, 0, 255, 0, 0, 255, 255], "red on top as read");
}

/// A picture mirrored left to right keeps a positive destination, its columns reversed.
#[test]
fn a_mirrored_picture_reverses_its_columns() {
    let mut t = target(1.0, 1.0);
    let place = Affine::new([-0.25, 0.0, 0.0, -0.25, 0.75, 0.5]);
    t.image(&pixmap(2, 1, &[255, 0, 0, 255, 0, 0, 255, 255]), place);
    let bytes = t.finish().unwrap();
    let recs = records(&bytes);
    assert_eq!(&recs[9].words()[4..6], &[360, 720]);
    let pic = read(&bytes);
    let Drawn::Bitmap(bm) = &pic.items[0].drawn else { panic!("a bitmap") };
    let Image::Rgba { data, .. } = &bm.image else { panic!("pixels") };
    assert_eq!(data.as_slice(), &[0, 0, 255, 255, 255, 0, 0, 255], "blue on the left as seen");
}

/// A turned picture goes through a world transform between a save and a restore.
#[test]
fn v9_a_turned_picture_has_a_world_transform() {
    let mut t = target(1.0, 1.0);
    // m = to_px × place = (0, 360, −360, 0, 1080, 360).
    let place = Affine::new([0.0, -0.25, -0.25, 0.0, 0.75, 0.75]);
    assert_eq!((t.to_px() * place).as_coeffs(), [0.0, 360.0, -360.0, 0.0, 1080.0, 360.0]);
    t.image(&pixmap(2, 1, &[255, 0, 0, 255, 0, 0, 255, 255]), place);
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (14, 424));
    let recs = records(&bytes);
    assert_eq!(recs[9].ty, 33);
    assert_eq!(recs[10].ty, 36);
    let xf: Vec<f32> = recs[10].words()[..6].iter().map(|v| f32::from_bits(*v)).collect();
    assert_eq!(xf, vec![0.0, 360.0, -360.0, 0.0, 1080.0, 360.0]);
    assert_eq!(recs[10].words()[6], 2);
    assert_eq!(recs[11].ty, 81);
    let w = recs[11].words();
    assert_eq!((w[4], w[5], w[16], w[17]), (0, 0, 2, 1));
    assert_eq!((recs[12].ty, recs[12].i32_at(0)), (34, -1));
    let pic = read(&bytes);
    let Drawn::Bitmap(bm) = &pic.items[0].drawn else { panic!("a bitmap") };
    let q = bm.quad;
    for (got, want) in q.iter().zip([[72.0, 24.0], [72.0, 72.0], [48.0, 24.0]]) {
        assert!((got[0] - want[0]).abs() < 1.0e-6 && (got[1] - want[1]).abs() < 1.0e-6, "{q:?}");
    }
}
