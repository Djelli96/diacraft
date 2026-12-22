use diacraft_engine::draw::length_unit;
use diacraft_units::Unit;
/// The root style's values, in the order of the groups: 3/8, 1/8, 1/4 and 1/8 inch, or 7.5, 2.5, 5 and 2.5 mm.
const ROOT_INCHES: [f64; GROUPS] = [0.375, 0.125, 0.25, 0.125];
/// The unit the tab shows lengths in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    Inches,
    Millimetres,
}

impl Shown {
    /// Millimetres where the page's scale is given in a metric unit on paper (a drawing in millimetres), inches otherwise.
        match length_unit(paper_unit).map(Unit::code) {
            Some("MM" | "CM" | "M" | "KM") => Shown::Millimetres,
            _ => Shown::Inches,
        }
    }

        match self {
            Shown::Inches => Unit::Inch,
            Shown::Millimetres => Unit::Millimetre,
        }
    }

        match self {
            Shown::Inches => "in",
            Shown::Millimetres => "mm",
        }
    }

    /// A length on paper, in inches, as a box shows it.
        number_text(self.unit().from_internal(inches))
    }

    /// The root's value of group `group`, as a box shows it.
        let table = if self == Shown::Inches { &ROOT_INCHES } else { &ROOT_MILLIMETRES };
        number_text(table.get(group).copied().unwrap_or(0.0))
    }
