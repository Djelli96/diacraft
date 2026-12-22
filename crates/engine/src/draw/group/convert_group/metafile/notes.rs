//! What a conversion of a metafile picture counts, once for each kind.

use std::collections::BTreeMap;

use diacraft_metafile::{Detail, Report};

/// The kinds met, each with its number.
#[derive(Clone, Debug, Default)]
pub(in super::super) struct Notes(BTreeMap<Said, u32>);

impl Notes {
        let held = self.0.entry(said).or_default();
        *held = held.saturating_add(n);
    }

    /// What the SVG reader counted.
        let mut out = Notes::default();
        for Note { kind, count } in notes {
            out.add_n(Said::Reader(*kind), *count);
        }
        out
    }

    /// Takes in what the reader of the metafile left out. What has the words of a kind counted here is counted with it.
        for (detail, n, _) in report.entries() {
            let said = match detail {
                Detail::GlyphIndexText | Detail::FontMissing => Said::NoLetters,
                Detail::BitmapUndecodable => Said::NoPicture,
                detail => Said::Record(*detail),
            };
            self.add_n(said, u32::try_from(*n).unwrap_or(u32::MAX));
        }
    }

        for (said, n) in &other.0 {
            self.add_n(*said, *n);
        }
    }

    /// One line for each kind, with its number.
