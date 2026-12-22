/// The rows selected on one tab: which, and the focus row, which Shift+click runs from and which the entries of the row menu that act on one row act on.
#[derive(Debug, Default, PartialEq, Eq)]
        self.rows = BTreeSet::from([row]);
        self.focus = Some(row);
    }

    /// Ctrl+click: the row joins the others, or leaves them.
        if !self.rows.remove(&row) {
            self.rows.insert(row);
        }
        self.focus = Some(row);
    }

    /// Shift+click: the run of rows from the focus row to `row` as `lines` shows them, top to bottom, in place of what was selected, or with it when `add`. With no focus
    /// row among the lines it is a click. The focus row stays, so that another Shift+click runs from it again.
        let place = |id: u32| lines.iter().position(|&line| line == id);
        let (Some(from), Some(to)) = (self.focus.and_then(place), place(row)) else {
            self.only(row);
            return;
        };
        if !add {
            self.rows.clear();
        }
        self.rows.extend(lines.iter().skip(from.min(to)).take(from.abs_diff(to) + 1).copied());
    }

    /// A right click: a row that is selected keeps the selection and becomes the focus row; another is selected alone first.
        if self.rows.contains(&row) {
            self.focus = Some(row);
        } else {
            self.only(row);
        }
    }
}

