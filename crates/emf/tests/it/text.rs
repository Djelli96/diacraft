//! Text: and its variants.

use diacraft_color::Rgba;
use diacraft_emf::{EmfArea, EmfOptions, EmfTarget, TextMode};
use diacraft_fonts::Face;
use diacraft_fonts::synth::SynthFont;
use diacraft_metafile::{Drawn, Placement, TextItem};
use diacraft_render::{Target, TextRun, TextSource};
use diacraft_text::PlacedGlyph;
use kurbo::Affine;

use crate::r;
use crate::support::{body, read, records, target};

pub(crate) fn face(family: &str, chars: &str) -> Face {
    Face::with_table_watch(SynthFont::new(family).chars(chars, 600).build(), |_| {}).expect("a face")
}

/// A run's glyphs and source: one glyph for each character of `text`, at frame x `xs` on y 0, the last advancing `last`.
pub(crate) struct Laid {
    text: String,
    byte_at: Vec<usize>,
    glyphs: Vec<PlacedGlyph>,
}

pub(crate) fn laid(face: &Face, text: &str, xs: &[f64], last: f64) -> Laid {
    let mut byte_at: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
    byte_at.push(text.len());
    let glyphs = text
        .chars()
        .enumerate()
        .map(|(i, c)| PlacedGlyph { gid: face.glyph_for(c), x: xs[i], y: 0.0, advance: xs.get(i + 1).map_or(last, |n| n - xs[i]), chars: i..i + 1 })
        .collect();
    Laid { text: text.to_owned(), byte_at, glyphs }
}

pub(crate) fn run<'a>(face: &'a Face, l: &'a Laid, to_paper: Affine) -> TextRun<'a> {
    TextRun {
        face,
        size: 1.0 / 6.0,
        x_scale: 1.0,
        color: Rgba { r: 0, g: 0, b: 0, a: 255 },
        glyphs: &l.glyphs,
        source: TextSource { text: &l.text, byte_at: &l.byte_at },
        to_paper,
        embolden: 0.0,
        slant: 0.0,
    }
}

pub(crate) fn v5() -> (Face, Laid) {
    let f = face("Quillsans", "Abç✓");
    let l = laid(&f, "Abç✓", &[0.0, 0.10, 0.18, 0.25], 0.12);
    (f, l)
}

fn text_item(bytes: &[u8]) -> TextItem {
    let pic = read(bytes);
    let texts: Vec<&TextItem> = pic.items.iter().filter_map(|i| if let Drawn::Text(t) = &i.drawn { Some(&**t) } else { None }).collect();
    assert_eq!(texts.len(), 1);
    texts[0].clone()
}

/// A run in a face's own glyphs is a font and one `EMR_EXTTEXTOUTW` with advances from the layout's places.
#[test]
fn v5_a_run_is_a_font_and_a_text_record() {
    let (f, l) = v5();
    let mut t = target(2.0, 0.5);
    assert!(t.wants_text());
    assert!(t.text_run(&run(&f, &l, Affine::translate((0.25, 0.25)))));
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (16, 756));
    let recs = records(&bytes);
    let font = &recs[9];
    assert_eq!((font.ty, font.body.len() + 8), (82, 368));
    assert_eq!(&font.words()[..6], &[5, (-240i32) as u32, 0, 0, 0, 400]);
    assert_eq!(&font.body[24..32], &[0, 0, 0, 1, 0, 0, 0, 0x22]);
    let name: Vec<u8> = "Quillsans".encode_utf16().flat_map(u16::to_le_bytes).collect();
    assert_eq!(&font.body[32..32 + name.len()], name.as_slice());
    assert!(font.body[32 + name.len()..96 + 256].iter().all(|b| *b == 0));
    assert_eq!(&font.body[352..360], &[0x64, 0x76, 0x00, 0x08, 0, 0, 0, 0]);
    let b = body(&bytes);
    assert_eq!(b[1], r!(37; 5));
    assert_eq!(b[2], r!(24; 0));
    let text = &recs[12];
    assert_eq!((text.ty, text.body.len() + 8), (84, 100));
    let w = text.words();
    assert_eq!(&w[..5], &[0, 0, 2879, 719, 1]);
    assert_eq!((f32::from_bits(w[5]), f32::from_bits(w[6])), (2540.0f32 / 1440.0, 2540.0f32 / 1440.0));
    assert_eq!(&w[7..17], &[360, 360, 4, 76, 0, 0, 0, 0, 0, 84]);
    let units: Vec<u16> = text.body[68..76].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
    assert_eq!(units, vec![0x41, 0x62, 0xE7, 0x2713]);
    assert_eq!(&w[19..23], &[144, 115, 101, 173]);
    assert_eq!(b[4..], [r!(37; 0x8000_000Eu32), r!(40; 5), r!(14; 0, 16, 20)]);

    let item = text_item(&bytes);
    assert_eq!(item.text, "Abç✓");
    assert_eq!(&*item.font.family, "Quillsans");
    assert!(!item.font.bold && !item.cell);
    assert_eq!(item.size, 240.0);
    let Placement::Origins(o) = &item.placement else { panic!("origins") };
    let want = [[24.0, 24.0], [33.6, 24.0], [41.266_667, 24.0], [48.0, 24.0]];
    assert_eq!(o.len(), want.len(), "four origins");
    for (g, w) in o.iter().zip(want) {
        assert!((g[0] - w[0]).abs() < 1.0e-3 && (g[1] - w[1]).abs() < 1.0e-3, "{o:?}");
    }
}

/// The advances of a run's text record.
fn advances(bytes: &[u8]) -> Vec<Vec<i32>> {
    records(bytes)
        .iter()
        .filter(|r| r.ty == 84)
        .map(|r| {
            let n = r.u32_at(36) as usize;
            let dx = r.u32_at(64) as usize - 8;
            (0..n).map(|k| r.i32_at(dx + 4 * k)).collect()
        })
        .collect()
}

/// Advances come from the rounded places, not the rounded steps.
#[test]
fn v5_places_not_steps() {
    let f = face("Quillsans", "A");
    let text = "AAAAAAAAAA";
    let xs: Vec<f64> = (0..10).map(|i| f64::from(i) * 0.01).collect();
    let l = laid(&f, text, &xs, 0.01);
    let mut t = target(2.0, 0.5);
    assert!(t.text_run(&run(&f, &l, Affine::translate((0.25, 0.25)))));
    let bytes = t.finish().unwrap();
    assert_eq!(advances(&bytes), vec![vec![14, 15, 14, 15, 14, 14, 15, 14, 15, 14]]);
}

/// What a GDI font cannot say is outlines, `text_run` answering false and writing nothing.
#[test]
fn v5_runs_a_font_cannot_say_are_outlines() {
    let (f, l) = v5();
    let at = Affine::translate((0.25, 0.25));
    let declined = |r: TextRun<'_>, mode: TextMode| {
        let mut t = EmfTarget::new(
            &EmfArea { left: 0.0, bottom: 0.0, right: 2.0, top: 0.5 },
            &EmfOptions { text: mode, dual: false, ..EmfOptions::default() },
        )
        .unwrap();
        assert!(!t.text_run(&r));
        assert!(diacraft_emf::is_nothing_drawn(&t.finish().unwrap_err()), "nothing written");
    };
    declined(TextRun { x_scale: 1.2, ..run(&f, &l, at) }, TextMode::AsText);
    // A made-up bold or slant, which the renderer hands over with the run is no GDI font's to say: outlines.
    declined(TextRun { embolden: 0.01, ..run(&f, &l, at) }, TextMode::AsText);
    declined(TextRun { slant: 0.2, ..run(&f, &l, at) }, TextMode::AsText);
    declined(TextRun { color: Rgba { r: 0, g: 0, b: 0, a: 128 }, ..run(&f, &l, at) }, TextMode::AsText);
    let long = face(&"Q".repeat(40), "Abç✓");
    let ll = laid(&long, "Abç✓", &[0.0, 0.10, 0.18, 0.25], 0.12);
    declined(run(&long, &ll, at), TextMode::AsText);
    let mut wrong = laid(&f, "Abç✓", &[0.0, 0.10, 0.18, 0.25], 0.12);
    wrong.glyphs[1].gid = wrong.glyphs[0].gid;
    declined(run(&f, &wrong, at), TextMode::AsText);
    // Right to left: the glyphs in visual order run backwards through the text.
    let mut rtl = laid(&f, "Abç✓", &[0.0, 0.10, 0.18, 0.25], 0.12);
    rtl.glyphs.reverse();
    for (i, g) in rtl.glyphs.iter_mut().enumerate() {
        g.x = [0.0, 0.10, 0.18, 0.25][i];
    }
    declined(run(&f, &rtl, at), TextMode::AsText);
    declined(run(&f, &l, Affine::new([1.0, 0.0, 0.0, -1.0, 0.25, 0.25])), TextMode::AsText);
    declined(run(&f, &l, Affine::new([1.0, 0.0, 0.3, 1.0, 0.25, 0.25])), TextMode::AsText);
    let mut t = EmfTarget::new(
        &EmfArea { left: 0.0, bottom: 0.0, right: 2.0, top: 0.5 },
        &EmfOptions { text: TextMode::AsOutlines, dual: false, ..EmfOptions::default() },
    )
    .unwrap();
    assert!(!t.wants_text());
    assert!(!t.text_run(&run(&f, &l, at)));
}

/// A run turned a quarter counterclockwise has an escapement of 900 and the same advances.
#[test]
fn v5_a_turned_run_has_its_angle() {
    let (f, l) = v5();
    let mut t = target(2.0, 2.0);
    assert!(t.text_run(&run(&f, &l, Affine::translate((1.0, 0.5)) * Affine::rotate(std::f64::consts::FRAC_PI_2))));
    let bytes = t.finish().unwrap();
    let font = records(&bytes).into_iter().find(|r| r.ty == 82).unwrap();
    assert_eq!(&font.words()[3..5], &[900, 900], "escapement and orientation");
    assert_eq!(advances(&bytes), vec![vec![144, 115, 101, 173]]);
}

/// A character beyond the plane is a surrogate pair, its first unit taking the advance.
#[test]
fn v5_beyond_the_plane_is_a_pair() {
    let f = face("Quillsans", "A\u{1D401}");
    let l = laid(&f, "A\u{1D401}", &[0.0, 0.10], 0.12);
    let mut t = target(2.0, 0.5);
    assert!(t.text_run(&run(&f, &l, Affine::translate((0.25, 0.25)))));
    let bytes = t.finish().unwrap();
    assert_eq!(advances(&bytes), vec![vec![144, 173, 0]]);
    let rec = records(&bytes).into_iter().find(|r| r.ty == 84).unwrap();
    let units: Vec<u16> = rec.body[68..74].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
    assert_eq!(units, vec![0x41, 0xD835, 0xDC01]);
    assert_eq!(text_item(&bytes).text, "A\u{1D401}");
}

/// A tab is not written; the run is two records, each with its own reference point.
#[test]
fn v5_a_tab_splits_the_run() {
    let f = face("Quillsans", "AB");
    let l = laid(&f, "A\tB", &[0.0, 0.10, 0.5], 0.12);
    let mut t = target(2.0, 0.5);
    assert!(t.text_run(&run(&f, &l, Affine::translate((0.25, 0.25)))));
    let bytes = t.finish().unwrap();
    let texts: Vec<(i32, i32, u32)> = records(&bytes).iter().filter(|r| r.ty == 84).map(|r| (r.i32_at(28), r.i32_at(32), r.u32_at(36))).collect();
    assert_eq!(texts, vec![(360, 360, 1), (1080, 360, 1)]);
    let fonts = records(&bytes).iter().filter(|r| r.ty == 82).count();
    assert_eq!(fonts, 1, "one font for both");
}
