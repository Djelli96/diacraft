/// The colour a layer is given when its Color box is ticked and no swatch was chosen: the table's second colour is white, the third red.
const DEFAULT_SWATCH: i64 = 2;
    /// The layers of the page taken out in the dialog: their names, and whether their shapes go too.
    removed: Vec<(String, bool)>,
        PropertiesDialog {
            page,
            rows: layers.iter().map(Row::of).collect(),
            removed: Vec::new(),
            selected: None,
            renaming: None,
            new_layer: None,
            confirm: None,
            unreferenced: false,
            swatch: None,
            error: None,
        }
    }

        let mut out: Vec<(&'static str, Value)> = Vec::new();
        for (name, shapes) in &self.removed {
            out.push(("layer.delete", json!({"page": self.page, "layer": name, "shapes": if *shapes { "delete" } else { "keep" }})));
        }
        for row in &self.rows {
            if let Some(params) = row.set_params(self.page) {
                out.push(("layer.set", params));
            }
        }
        for row in self.rows.iter().filter(|r| r.was.is_none()) {
            out.push(("layer.add", row.add_params(self.page)));
        }
        if self.unreferenced {
            out.push(("layer.delete", json!({"page": self.page, "unreferenced": true})));
        }
        out
    }

        if at >= self.rows.len() {
            return;
        }
        let row = self.rows.remove(at);
        if let Some(was) = row.was {
            self.removed.push((was.name, with_shapes));
        }
        self.selected = None;
        self.renaming = None;
        self.confirm = None;
    }

    /// OK of the New Layer dialog: the layer joins the list, selected, and is made by this dialog's OK or Apply.
        self.rows.push(Row::made(name));
        self.selected = Some(self.rows.len().saturating_sub(1));
    }

    /// The first colour of the table that the swatch row would choose, for a Color box that is ticked with none chosen.
        self.swatch.or_else(|| table.get(usize::try_from(DEFAULT_SWATCH).unwrap_or(0)).copied())
    }
}

