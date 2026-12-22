/// What the dialog has typed and chosen, apart from the drawing until OK.
#[derive(Clone, Debug)]
    /// The Page Size tab: the choice made, the family the family box shows (a group of the size table), the named size chosen, the typed width
    /// and height (Custom size) in `size_unit`, which is [`custom_unit`] of the units the draft measures in.
    /// The Drawing Scale tab: the choice made, the family the family box shows (a `DrawingScaleType`) and the scale of it the scale box shows,
    /// and the custom scale's two lengths and their units.
    /// The size on paper, in inches, that a length typed in those boxes gave, kept whole: the custom size's two boxes show it to six places, and OK sends
    /// these numbers while the boxes still show them (so that 7425 mm at 1 : 25 is 297 mm and not a hair less).
impl Draft {
    /// While Pre-defined scale is chosen, the greyed Custom scale boxes show the scale chosen: its length on paper and its length in the drawing (1 mm and
    /// 1 m for 1 : 1000).
        if self.scale_option != ScaleOption::Predefined {
            return;
        }
        if let Some(preset) = SCALES.iter().find(|s| s.id == self.scale_preset) {
            (self.scale_paper, self.scale_paper_unit) = scale_length(preset.paper, false);
            (self.scale_drawing, self.scale_drawing_unit) = scale_length(preset.drawing, true);
        }
    }

    /// Makes the page `size` inches on paper, a custom size, as a length typed in the Page size (in measurement units) boxes asks: the page is held the
    /// way the size is, so that OK does not turn it back. The Custom size boxes show it in `unit`.
        self.exact = Some(size);
        self.size_unit = unit;
        self.width = size_text(size.0, unit);
        self.height = size_text(size.1, unit);
        self.size_option = SizeOption::Custom;
        self.orientation = Orientation::of(size.0, size.1);
    }

    /// Whether the Custom size boxes show the exact size the draft holds, and that size in inches.
        self.exact.filter(|(w, h)| self.width == size_text(*w, self.size_unit) && self.height == size_text(*h, self.size_unit))
    }

    /// Shows the Custom size boxes in `unit`, for the size they hold: what is typed in them is read in the unit they were in and shown in the new one. A text that is
    /// no length is left as it is, and the size is kept whole in inches while both boxes can be read, so that a unit chosen and chosen back loses no digit.
        if unit == self.size_unit {
            return;
        }
        let was = self.size_unit;
        let held = self.exact_shown();
        let read = |text: &str, exact: Option<f64>| exact.or_else(|| typed_size(text, was));
        let (width, height) = (read(&self.width, held.map(|h| h.0)), read(&self.height, held.map(|h| h.1)));
        if let Some(inches) = width {
            self.width = size_text(inches, unit);
        }
        if let Some(inches) = height {
            self.height = size_text(inches, unit);
        }
        if let Some(both) = width.zip(height) {
            self.exact = Some(both);
        }
        self.size_unit = unit;
    }

    /// The custom size the two boxes ask for, in inches: the exact size a typed length gave (or the page's own) while the boxes still show it, else what they hold, read
    /// in the unit they are in: a plain number is that unit's, and a length with a unit is taken in it.
        self.exact_shown().or_else(|| typed_size(&self.width, self.size_unit).zip(typed_size(&self.height, self.size_unit)))
    }

    /// The draft of the page `base` says, on a page whose units are metric or not (`metric`).
        let (paper_value, drawing_value) = (base.scale.paper, base.scale.drawing);
        let paper_unit = unit_spelling(&base.scale.paper_unit);
        let drawing_unit = unit_spelling(&base.scale.drawing_unit);
        // A page at a listed scale opens on its family and scale; a page with no scale, or a custom one, holds the family it would open on.
        let (opening_family, opening_preset) = opening_scale();
        let (scale_option, scale_family, scale_preset) = match base.scale.preset {
            Some(p) if p.kind == 0 => (ScaleOption::None, opening_family, opening_preset),
            Some(p) => (ScaleOption::Predefined, p.kind, p.id),
            None => (ScaleOption::Custom, opening_family, opening_preset),
        };
        // The Page Size tab opens on the family that holds the page's size, with that size chosen; on Custom size when none does; and on Auto Size
        // when the page grows by itself.
        let (size_family, size_preset) = base.size.map_or_else(|| opening_size(metric), |s| (s.group, s.id));
        // The Custom size boxes show the page in the unit its measurement units give them, and the page's own size is the exact one they show.
        let size_unit = custom_unit(base.units, metric);
        let size_option = if base.auto_size {
            SizeOption::Auto
        } else if base.size.is_some() {
            SizeOption::Predefined
        } else {
            SizeOption::Custom
        };
        Draft {
            name: base.name.clone(),
            size_option,
            size_family,
            size_preset,
            width: size_text(base.width, size_unit),
            height: size_text(base.height, size_unit),
            size_unit,
            metric,
            orientation: base.orientation,
            orientation_chosen: false,
            paper: None,
            paper_way: base.paper.orientation,
            scale_option,
            scale_family,
            scale_preset,
            scale_paper: number_text(in_unit(paper_value, paper_unit)),
            scale_paper_unit: paper_unit,
            scale_drawing: number_text(in_unit(drawing_value, drawing_unit)),
            scale_drawing_unit: drawing_unit,
            background: base.background,
            back_page: base.back_page,
            units: None,
            real_width: String::new(),
            real_height: String::new(),
            exact: Some((base.width, base.height)),
        }
    }
}

/// The family and the size the family box and the size list hold on a page with no named size: A4 of Metric (ISO) on a metric page, Letter of
/// Standard on any other (ours).
fn opening_size(metric: bool) -> (&'static str, &'static str) {
    let id = if metric { "a4" } else { "letter" };
    size_preset(id).or_else(|| SIZES.first()).map_or(("Standard", "letter"), |s| (s.group, s.id))
}

fn opening_scale() -> (u8, &'static str) {
    first_scale(METRIC).or_else(|| SCALES.iter().find(|s| s.kind != 0)).map_or((METRIC, NO_SCALE), |s| (s.kind, s.id))
}

/// A length of a listed scale as the Custom scale boxes show it: its number and its unit's spelling. With `larger`, the length is shown in the largest
/// as 1 mm and 1 m).
fn scale_length((value, unit): (f64, Unit), larger: bool) -> (String, &'static str) {
    let inches = unit.to_internal(value);
    let (us, metric) = (UNITS.get(..4).unwrap_or(&[]), UNITS.get(4..).unwrap_or(&[]));
    let kind = if metric.iter().any(|u| u.eq_ignore_ascii_case(unit.code())) { metric } else { us };
    let whole = |n: f64| n >= 1.0 && (n - n.round()).abs() <= 1.0e-9 * n.max(1.0);
    let chosen = if larger {
        kind.iter().rev().copied().find(|u| length_unit(u).is_some_and(|l| whole(l.from_internal(inches)))).unwrap_or_else(|| spelling_of(unit))
    } else {
        spelling_of(unit)
    };
    (number_text(in_unit(inches, chosen)), chosen)
}

    length_text(inches, unit)
}

/// A length typed in a Custom size box, in inches: a plain number is in `unit`, and a length with a unit is taken in it (`10 in`, `25 cm`); `None` for text that
/// is no length, and for a length that is not above 0.
    parse_length(text, unit).ok().filter(|inches| inches.is_finite() && *inches > 0.0)
}

