
/// What the walk of the properties elements of a **style sheet's** style collects for the style's own slot: what no cell reads, and the lengths that no
/// cell spells in the unit they were written in. Borrowed from the tree, and charged before any of it is copied ([`odf_style`]).
#[derive(Default)]
    /// The properties element's name, the attribute's name and its value, of each attribute no cell reads (DiaCraft's own, which its writer writes again, are not among them),
    /// and of those a style's remainder keeps besides, each once ([`Collect::hold`]).
}

impl<'t> Collect<'t> {
    /// Holds `value` for the attribute `attribute` of the properties element named `holder`, **once**: `true` the first time, and the first value stays. The elements of one name come to
    /// one element in a style's remainder, which is XML only while it names an attribute once; and one attribute is met twice, by the values the cells only approximate and by those no
    /// cell reads (an underline's colour and width), or in two properties elements of one name.
        let first = self.held.insert((holder, attribute));
        if first {
            self.unmapped.push((holder, attribute, value));
        }
        first
    }

    /// Collects the attribute `attribute` of the properties element named `holder` that no cell reads, with the declaration of its prefix when the model does not hold it.
        if !self.hold(holder, attribute, value) {
            return;
        }
        let Some((prefix, _)) = attribute.split_once(':') else { return };
        self.declare(names, holder, prefix);
    }

        if prefix == "xml" || prefix == "xmlns" {
            return;
        }
        if let Some(uri) = names.binding_since(prefix, self.style_depth).or_else(|| names.local_binding(prefix))
        {
            let bindings = self.declared.entry(holder).or_default();
            if !bindings.iter().any(|(seen, _)| *seen == prefix) {
                bindings.push((prefix, uri));
            }
        }
    }
}

