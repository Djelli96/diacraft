use super::*;
use std::sync::Arc;

fn chars(s: &str) -> TextPart {
    TextPart::Chars(Arc::from(s))
}

#[test]
fn the_rows_at_a_character_are_the_markers_before_it() {
    let parts = vec![TextPart::Cp(0), TextPart::Pp(0), chars("He"), TextPart::Cp(1), chars("ll"), TextPart::Tp(2), TextPart::Cp(0), chars("o")];
    assert_eq!(rows_at(&parts, 0), (0, 0, 0));
    assert_eq!(rows_at(&parts, 1), (0, 0, 0));
    assert_eq!(rows_at(&parts, 2), (1, 0, 0));
    assert_eq!(rows_at(&parts, 4), (0, 0, 2));
    assert_eq!(rows_at(&parts, 99), (0, 0, 2), "past the end: the last markers");
    assert_eq!(rows_at(&[], 0), (0, 0, 0));
}

#[test]
fn line_spacing_and_bullet_size_read_back_what_they_write() {
    for spacing in [LineSpacing::Percent(120.0), LineSpacing::Points(14.0)] {
        let back = LineSpacing::from_cell(spacing.cell());
        match (spacing, back) {
            (LineSpacing::Percent(a), LineSpacing::Percent(b)) | (LineSpacing::Points(a), LineSpacing::Points(b)) => {
                assert!((a - b).abs() < 1e-9)
            }
            _ => panic!("{spacing:?} read back as {back:?}"),
        }
    }
    assert_eq!(LineSpacing::from_cell(0.0), LineSpacing::Percent(100.0), "0 is one size's height");
    assert_eq!(BulletSize::from_cell(-1.0), BulletSize::Percent(100.0));
    assert_eq!(BulletSize::from_cell(0.0), BulletSize::Percent(100.0), "0 is the size of the text");
    assert!(LineSpacing::Percent(0.0).check().is_err() && LineSpacing::Points(f64::NAN).check().is_err());
    assert!(BulletSize::Percent(1001.0).check().is_err() && BulletSize::Points(12.0).check().is_ok());
}

#[test]
fn stops_are_sorted_and_a_place_twice_or_past_sixty_is_refused() {
    let stop = |position: f64| TabStop { position, align: TabAlign::Left };
    let sorted = sorted_stops("tabs", &[stop(3.0), stop(1.0)]).unwrap();
    assert_eq!(sorted.iter().map(|s| s.position).collect::<Vec<_>>(), [1.0, 3.0]);
    assert!(sorted_stops("tabs", &[stop(1.0), stop(1.0)]).is_err());
    assert!(sorted_stops("tabs", &[stop(-0.5)]).is_err());
    assert!(sorted_stops("tabs", &[stop(f64::INFINITY)]).is_err());
    let many: Vec<TabStop> = (0..61).map(|n| stop(f64::from(n) * 0.1)).collect();
    assert!(sorted_stops("tabs", &many).is_err());
    assert!(sorted_stops("tabs", &many[..60]).is_ok());
}

#[test]
fn position_and_tab_alignment_words_and_cells_agree() {
    for p in [Position::Normal, Position::Superscript, Position::Subscript] {
        assert_eq!(Position::from_word(p.word()), Some(p));
        assert_eq!(Position::from_cell(f64::from(p.cell())), p);
    }
    for a in TabAlign::ALL {
        assert_eq!(TabAlign::from_word(a.word()), Some(a));
        assert_eq!(TabAlign::from_cell(f64::from(a.cell())), a);
    }
    assert_eq!(TabAlign::from_cell(4.0), TabAlign::Decimal, "4 and above read as decimal");
    assert_eq!(Position::from_cell(f64::NAN), Position::Normal);
}
