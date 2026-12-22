// ---- the fields ------------------------------------------------------------------------------------------------------------------

/// What `shape.reflection` writes; a field left `None` is left alone. Transparency and size are percent, blur and distance points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub transparency: Option<f64>,
    pub size: Option<f64>,
    pub blur: Option<f64>,
    pub distance: Option<f64>,
}
        *self == ReflectionFormat::default()
    }

    /// `self` with every field `over` gives in place of its own.
        ReflectionFormat {
            transparency: over.transparency.or(self.transparency),
            size: over.size.or(self.size),
            blur: over.blur.or(self.blur),
            distance: over.distance.or(self.distance),
        }
    }
}

