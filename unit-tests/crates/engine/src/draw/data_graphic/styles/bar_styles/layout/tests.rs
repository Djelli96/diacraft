use super::*;

fn word(side: Side) -> Option<Word> {
    Some(Word { side, points: 8.0, lines: 1 })
}

#[test]
fn every_place_of_two_words_lies_inside_the_cell_and_apart() {
    let sides = [Side::Hidden, Side::Left, Side::Right, Side::Top, Side::Bottom, Side::Interior];
    for label in sides {
        for value in sides {
            for taller in [false, true] {
                let cell = arrange((60.0, 20.0), None, taller, word(label), word(value));
                let boxes: Vec<(f64, f64, f64, f64)> =
                    [Some(cell.body), cell.label.map(|p| p.0), cell.value.map(|p| p.0)].into_iter().flatten().collect();
                for (l, t, w, h) in boxes {
                    assert!(l >= -1e-9 && t >= -1e-9 && l + w <= cell.size.0 + 1e-9 && t + h <= cell.size.1 + 1e-9, "{label:?} {value:?}");
                }
                assert_eq!(cell.label.is_some(), label != Side::Hidden);
                assert_eq!(cell.value.is_some(), value != Side::Hidden);
                if let (Some((a, _)), Some((b, _))) = (cell.label, cell.value) {
                    let apart = a.0 + a.2 <= b.0 + 1e-9 || b.0 + b.2 <= a.0 + 1e-9 || a.1 + a.3 <= b.1 + 1e-9 || b.1 + b.3 <= a.1 + 1e-9;
                    assert!(apart, "{label:?} {value:?}: {a:?} {b:?}");
                }
            }
        }
    }
}

#[test]
fn a_place_is_named_in_any_letter_case() {
    assert_eq!(Side::named("not shown"), Some(Side::Hidden));
    assert_eq!(Side::named(" Interior "), Some(Side::Interior));
    assert_eq!(Side::named("under"), None);
}
