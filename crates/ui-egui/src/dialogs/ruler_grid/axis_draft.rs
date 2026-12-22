        AxisDraft {
            grid: a.grid,
            min_spacing: length_text(a.min_spacing, unit),
            grid_origin: length_text(a.grid_origin, unit),
            subdivisions: a.subdivisions,
            ruler_zero: length_text(a.ruler_zero, unit),
        }
    }

        json!({
            "grid": self.grid.word(),
            "min_spacing": self.min_spacing,
            "grid_origin": self.grid_origin,
            "subdivisions": self.subdivisions.word(),
            "ruler_zero": self.ruler_zero,
        })
    }

        match field {
            LengthField::MinSpacing => &self.min_spacing,
            LengthField::GridOrigin => &self.grid_origin,
            LengthField::RulerZero => &self.ruler_zero,
        }
    }
}

