        match (self.no_show || (self.no_fill && self.no_line), self.no_fill, self.no_line) {
            (true, ..) => Class::Hidden,
            (false, false, false) => Class::Both,
            (false, false, true) => Class::FillOnly,
            (false, true, _) => Class::StrokeOnly,
        }
    }

        match &self.body {
            Body::Runs(runs) => runs,
            Body::Ellipse(_) => &[],
        }
    }

        matches!(self.class(), Class::Both | Class::StrokeOnly)
    }

    /// The single or closed: a section whose runs one ring through them fills as its subpaths do.
