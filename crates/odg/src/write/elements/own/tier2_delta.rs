//! What a shape's sheet changed that the file's own markup cannot say, so that DiaCraft's extension carries it: cells that are new or differ, and the names of those the model lost; sections the same way; and whether the shape's names or its links to a master changed.

use crate::ext::units::{Place, Unit};

/// What the markup of a file says of a cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Said {
    Number(f64),
    Nothing,
    /// Something that no fingerprint is kept of.
    Unjudged,
}

/// What a shape's sheet changed that the file's own markup cannot say, so that DiaCraft's extension carries it: cells that are new or differ, and the
/// names of those the model lost; sections the same way; and whether the shape's names or its links to a master changed.
#[derive(Clone, Debug, Default)]
pub(crate) struct Tier2Delta {
    pub cells: diacraft_doc::Cells,
    pub removed_cells: Vec<String>,
    pub sections: Vec<std::sync::Arc<diacraft_doc::Section>>,
    pub removed_sections: Vec<diacraft_doc::SectionKey>,
    /// `Name`, `NameU`, `Master`, `MasterShape` or the flags of a rename differ from the baseline's.
    pub fields: bool,
    /// The rows of the text that ride differ from the baseline's, or its markers do: the text rides with its rows as the model has them.
    pub text: bool,
    /// The text rides with its rows though the data of the file carries neither ([`rides_anew`](crate::write::paragraphs::runs::rides_anew)); `text` is set beside it.
    pub rides: bool,
    /// The shape holds the switch of a gradient (`FillGradientEnabled`) no more, and its fill is a plain one in the file and after the save: the data that says the switch is gone says so beside a 0.
    pub plain_fill: bool,
    /// The name the element's `draw:name` is written with, for a shape the person renamed.
    pub draw_name: Option<std::sync::Arc<str>>,
    /// The inherited style cells (`F="Inh"`) among [`Tier2Delta::cells`] that the save also writes as attributes, fingerprinted by what it writes.
    pub inherited_written: Vec<diacraft_doc::CellName>,
    /// The cells the data carries whose markup the edit of another cell writes, each with what the markup says of it then.
    pub restated: Vec<(&'static str, Said)>,
    /// For a member of a turned or flipped group, the turn and flip cells among [`Tier2Delta::cells`] **as a read gives them**, in the group's frame. The data is written as the page
    /// shows them, and the check of the file made compares these.
    pub read_as: diacraft_doc::Cells,
    /// The lengths whose unit the file does not say yet, for the `units` of the data.
    pub units: Vec<(Place, Unit)>,
}

impl Tier2Delta {
    /// The text rides with its rows as the model has them; `anew` where the data of the file carries neither.
    pub(crate) fn text_rides(&mut self, anew: bool) {
        (self.text, self.rides) = (true, anew);
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.units.is_empty() && self.says_nothing_but_units()
    }

    /// Whether the edit gives the data units and nothing else, which makes the shape no shape that carries data.
    pub(crate) fn only_units(&self) -> bool {
        !self.units.is_empty() && self.says_nothing_but_units()
    }

    fn says_nothing_but_units(&self) -> bool {
        self.cells.is_empty()
            && self.removed_cells.is_empty()
            && self.sections.is_empty()
            && self.removed_sections.is_empty()
            && !self.fields
            && !self.text
            && !self.plain_fill
            && self.restated.is_empty()
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/own/tier2_delta/tests.rs"]
mod tests;
