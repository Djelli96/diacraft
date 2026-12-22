/// The offset the dialog opens with, across and up, in drawing inches: an inch and half an inch, or 25 mm and 12.5 mm on a metric page.
const START_ACROSS_US: f64 = 1.0;
/// What the fields hold.
#[derive(Clone, Debug, PartialEq)]
}

impl Draft {
    /// What the dialog opens with, in `unit` (`metric`: on a metric page): the offer across and up, and the same offset as a distance and an angle. `polar` is the Direction it opens on.
        let (across, up) = if metric { (START_ACROSS_METRIC, START_UP_METRIC) } else { (START_ACROSS_US, START_UP_US) };
        Self {
            polar,
            x: length_text(across, unit),
            y: length_text(up, unit),
            distance: long_length_text(across.hypot(up), unit),
            angle: format!("{} deg", five_places(up.atan2(across).to_degrees())),
            duplicate: false,
        }
    }
}

/// A number to five places with no trailing zeros: the derived values of the offer, which four places would cut short.
fn five_places(n: f64) -> String {
    format!("{n:.5}").trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// A length in inches in `unit` to five places, as `length_text` shows it to four.
fn long_length_text(inches: f64, unit: Unit) -> String {
    if unit == Unit::FeetInches {
        return length_text(inches, unit);
    }
    let value = five_places(unit.from_internal(inches));
    let name = short_name(unit);
    if name.is_empty() { value } else { format!("{value} {name}") }
}

