
use diacraft_engine::doc::data_sets::{Column, ColumnType};


macro_rules! moves_of {
    ($range:ident, $n:literal) => {
        #[kani::proof]
        #[kani::unwind(6)]
        fn $range() {
            let places: [usize; $n] = kani::any();
            let lines: Vec<Line> = places.iter().map(|&p| line(p)).collect();
            let moved = moves(&lines);
            assert!(moved.len() <= $n);
            for (i, &at) in moved.iter().enumerate() {
                assert!(at < $n);
                if let Some(before) = i.checked_sub(1).and_then(|b| moved.get(b)) {
                    assert!(*before < at);
                }
            }
            kani::cover!((places[0] == usize::MAX) & !moved.is_empty(), "a place past the last");
            kani::cover!(($n > 1) & (places[0] == places[$n - 1]), "two lines of one place");
        }
    };
}


/// A line of the dialog whose column stood at `place` when the dialog opened.
fn line(place: usize) -> Line {
    Line {
        was: Column::new("", ""),
        place,
        name: String::new(),
        visible: true,
        width: String::new(),
        shown: Typing {
            kind: ColumnType::String,
            unit: None,
            duration: String::new(),
            currency: String::new(),
            calendar: 0,
            language: String::new(),
            hyperlink: false,
        },
        typing: None,
    }
}
