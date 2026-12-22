}

impl<'t> Side<'_, 't> {
    /// A step for the child at `index` (whose place is `place`) under the step `parent`.
        let name = self.flat.el(index).map_or("", |el| el.name.as_str());
        self.segs.push(Seg { parent, name, label: self.flat.label(index), ordinal: place.0, indexed: place.1 });
        self.segs.len() - 1
    }
}
