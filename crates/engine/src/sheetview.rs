
mod cell;
mod eval;
mod lines;
mod outline;
mod show;
mod target;
mod text;

pub use cell::{CellView, FromView, Origin};
pub use lines::{Line, LineKind, Lines, RowView, read_lines};
pub use outline::{Counts, Options, Outline, SectionInfo, Slot, ViewError, line_at};
pub(crate) use eval::fault_of;
pub(crate) use lines::row_key_json;
pub(crate) use outline::{label_of, name_of};
pub(crate) use text::{default_at, is_sketch_percent, kind_word};

pub const MAX_LINES_PER_READ: usize = 2_000;

/// The lines a read gives when it is not told.

/// The most characters of a formula, a value or a shown text a read gives of one cell; `truncated` says it was cut, and `sheet.cell` gives the whole.
pub const MAX_FORMULA_CHARS: usize = 4_096;

/// The most text an answer holds, in bytes as accounted: a read stops after the line that passes it, with `more`.
pub const MAX_ANSWER_BYTES: usize = 8 * 1024 * 1024;

pub const MAX_OUTLINE_LINES: u64 = 1_000_000;

/// The most steps of the evaluator a dry run takes.
pub const EVALUATE_STEPS: u64 = 200_000;

/// The most sections a read may be asked for by name.

/// `count` of a read: a whole number from 1 to [`MAX_LINES_PER_READ`], or the default when it is left out. `None` for a number outside them.
    match count {
        None => Some(DEFAULT_LINES),
        Some(n) if (1..=MAX_LINES_PER_READ as u64).contains(&n) => usize::try_from(n).ok(),
        Some(_) => None,
    }
}
