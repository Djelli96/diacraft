
use diacraft_engine::doc::data_sets::{Column, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH};
        Line {
            was: column.clone(),
            place,
            name: column.display_name.to_string(),
            visible: column.visible,
            width: column.width.to_string(),
            shown: Typing::of(column, drawing_language, first_currency),
            typing: None,
        }
    }

        self.name != *self.was.display_name
    }

    /// Whether the width box holds another text than the column's width: a width a file gave, in range or not, is left as it is.
        self.width.trim() != self.was.width.to_string()
    }

    /// The width typed, when it is one a column takes. A thousands comma is taken.
        let digits: String = self.width.trim().chars().filter(|c| *c != ',').collect();
        digits.parse().ok().filter(|w| (MIN_COLUMN_WIDTH..=MAX_COLUMN_WIDTH).contains(w))
    }
}
