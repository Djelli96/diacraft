//!
//! Called: `arrange((f64, f64), Option<(f64, f64, f64, f64)>, bool, Option<Word>, Option<Word>) -> Cell`, `Side`, `Word` and `Cell`'s fields.

use super::{Side, Word, arrange};

macro_rules! the_words_stand_round_the_drawing {
    ($name:ident, $label:expr) => {
        #[kani::proof]
        #[kani::unwind(8)]
        fn $name() {
            let (drawn, high) = (pick([60.0, 0.0]), 20.0);
            let within: bool = kani::any();
            let (wide, interior) = if within { (drawn + 26.0, Some((drawn, 0.0, 26.0, high))) } else { (drawn, None) };
            let label = Word { side: $label, points: pick([8.0, 36.0]), lines: pick([1, 2]) };
            let (points, lines) = (pick([8.0, 36.0]), pick([1, 2]));
            let taller: bool = kani::any();
            for side in SIDES {
                let value = Word { side, points, lines };
                let cell = arrange((wide, high), interior, taller, Some(label), Some(value));
                assert_eq!(cell.label.is_some(), label.side != Side::Hidden);
                assert_eq!(cell.value.is_some(), side != Side::Hidden);
                assert!(inside(cell.size, cell.body));
                if let Some((frame, align)) = cell.label {
                    assert!(inside(cell.size, frame) & (align <= 2));
                }
                if let Some((frame, align)) = cell.value {
                    assert!(inside(cell.size, frame) & (align <= 2));
                }
                if let (Some((a, _)), Some((b, _))) = (cell.label, cell.value) {
                    let apart = (a.0 + a.2 <= b.0) | (b.0 + b.2 <= a.0) | (a.1 + a.3 <= b.1) | (b.1 + b.3 <= a.1);
                    assert!(apart);
                }
                kani::cover!(taller & within & (side == Side::Interior), "words inside a drawing that grows");
            }
        }
    };
}

const SIDES: [Side; 6] = [Side::Hidden, Side::Left, Side::Right, Side::Top, Side::Bottom, Side::Interior];

/// One of `list`.
fn pick<T: Copy, const N: usize>(list: [T; N]) -> T {
    let at: usize = kani::any();
    kani::assume(at < N);
    list[at]
}

/// Whether the box `(left, top, width, height)` lies inside a cell of `size`.
fn inside(size: (f64, f64), (left, top, width, height): (f64, f64, f64, f64)) -> bool {
    (left >= 0.0) & (top >= 0.0) & (left + width <= size.0) & (top + height <= size.1)
}

