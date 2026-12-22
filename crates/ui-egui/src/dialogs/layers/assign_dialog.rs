
/// Whether the layer named in the New Layer dialog that Assign to Layer opens by itself starts ticked in the Layer dialog. Provisional until the reference's own answer is
/// read (R34 (a)). A layer made with New... starts ticked either way.
const PROMPT_LAYER_STARTS_TICKED: bool = true;

impl AssignDialog {
    /// The commands OK sends: the layers made, then the assignment that turns boxes on and the one that turns them off.
        let mut out: Vec<(&'static str, Value)> = Vec::new();
        for row in self.rows.iter().filter(|r| r.ix.is_none()) {
            out.push(("layer.add", json!({"page": self.page, "name": row.name})));
        }
        let named = |want: Tri| -> Vec<String> { self.rows.iter().filter(|r| r.now == want && r.now != r.start).map(|r| r.name.clone()).collect() };
        for (mode, layers) in [("add", named(Tri::On)), ("remove", named(Tri::Off))] {
            if !layers.is_empty() {
                out.push((
                    "layer.assign",
                    json!({"page": self.page, "ids": self.ids, "layers": layers, "mode": mode, "preserve_members": self.preserve}),
                ));
            }
        }
        out
    }

        if let Some(row) = self.rows.get_mut(at) {
            row.now = if row.now == Tri::On { Tri::Off } else { Tri::On };
        }
    }

    /// OK of the New Layer dialog: the layer joins the list, and is made with the assignment by this dialog's own OK, in one step (provisional until the reference's own
    /// answer is read, R34 (a)). `prompt` says that the dialog opened by itself, on a page with no layer.
        let now = if prompt && !PROMPT_LAYER_STARTS_TICKED { Tri::Off } else { Tri::On };
        self.rows.push(AssignRow { ix: None, name, locked: false, start: Tri::Off, now });
    }
}

