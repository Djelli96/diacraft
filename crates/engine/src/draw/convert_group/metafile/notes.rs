//! What a conversion of a metafile picture counts, once for each kind.

use std::collections::BTreeMap;

use diacraft_metafile::{Detail, Report};
use diacraft_svg::read::{Note, NoteKind};

/// Something shown differently, or left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in super::super) enum Said {
    /// What the SVG reader counts too, in its words.
    Reader(NoteKind),
    /// A clip that cut an item which is kept whole.
    Clip,
    /// Text of glyph indices or of a symbol font.
    NoLetters,
    /// A bitmap that does not decode.
    NoPicture,
    /// A gradient along a line.
    LineGradient,
    /// A bitmap drawn into a slanted box.
    Slanted,
    /// An item past what a drawing may hold.
    TooFar,
    /// What the reader of the metafile left out.
    Record(Detail),
}

impl Said {
    pub fn words(self) -> &'static str {
        match self {
            Said::Reader(kind) => kind.words(),
            Said::Clip => "a clip was dropped",
            Said::NoLetters | Said::Record(Detail::GlyphIndexText | Detail::FontMissing) => "text with no letters to give was left out",
            Said::NoPicture | Said::Record(Detail::BitmapUndecodable) => "a picture that cannot be read was left out",
            Said::LineGradient => "a line with a gradient has its first colour",
            Said::Slanted => "a slanted picture is drawn upright",
            Said::TooFar => "a part too far from the picture was left out",
            Said::Record(Detail::GdiFallback) => "the plain records of the file were used, as the picture used them",
            Said::Record(Detail::EmfPlusMisplaced) => "the plain records of the file were used, as its other records are out of place",
            Said::Record(Detail::RecordSkipped) => "records DiaCraft does not draw were left out",
            Said::Record(Detail::CutShort) => "the file is cut short",
            Said::Record(Detail::CapReached) => "the file holds more than DiaCraft draws",
        }
    }
}

/// The kinds met, each with its number.
#[derive(Clone, Debug, Default)]
pub(in super::super) struct Notes(BTreeMap<Said, u32>);

impl Notes {
    pub fn add(&mut self, said: Said) {
        self.add_n(said, 1);
    }

    pub fn add_n(&mut self, said: Said, n: u32) {
        let held = self.0.entry(said).or_default();
        *held = held.saturating_add(n);
    }

    /// What the SVG reader counted.
    pub fn of_reader(notes: &[Note]) -> Notes {
        let mut out = Notes::default();
        for Note { kind, count } in notes {
            out.add_n(Said::Reader(*kind), *count);
        }
        out
    }

    /// Takes in what the reader of the metafile left out. What has the words of a kind counted here is counted with it.
    pub fn report(&mut self, report: &Report) {
        for (detail, n, _) in report.entries() {
            let said = match detail {
                Detail::GlyphIndexText | Detail::FontMissing => Said::NoLetters,
                Detail::BitmapUndecodable => Said::NoPicture,
                detail => Said::Record(*detail),
            };
            self.add_n(said, u32::try_from(*n).unwrap_or(u32::MAX));
        }
    }

    pub fn absorb(&mut self, other: &Notes) {
        for (said, n) in &other.0 {
            self.add_n(*said, *n);
        }
    }

    /// One line for each kind, with its number.
    pub fn lines(&self) -> impl Iterator<Item = String> + '_ {
        self.0.iter().map(|(said, n)| format!("{} ({n})", said.words()))
    }
}
