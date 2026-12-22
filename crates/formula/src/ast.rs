//! The tree of a parsed formula.
//!
//! The tree is what the text says and no more. It holds names as written (the case of a cell name matters,
//! and a function name is matched without regard to case by whoever evaluates it), numbers as
//! written (`2.54 cm` is 2.54 and the unit `CM`, not the stored 1), and an operator as an operator: `a + b` is [`Expr::Binary`]
//! and `_ADD(a, b)` is a call, though both mean the same. Parentheses leave no node, only
//! the shape they give. Nothing here is evaluated, and no name is looked up.

use std::sync::Arc;

use diacraft_units::{Quantity, Unit};
    /// tree holds one of them; a tree built by hand may hold any text, and then its print does not parse back.
    /// A GUID in braces with no quotes: `{`, eight, four, four, four and twelve hexadecimal digits with hyphens between, `}`
/// A number literal. It holds the numbers as written, never negative (a sign before a number is a [`UnaryOp`]) and always
    /// for [`ImplicitMeasure`], which the evaluator knows. A `DT` literal is stored as written, like `DL` (M1 Ruling
    /// 42): the units table has it so, and nothing here treats it apart.
/// The function spelling of `%`.
pub const PERCENT_FUNCTION: &str = "_PCT";

/// One part of a sheet qualifier, before a `!`.
#[derive(Clone, Debug, PartialEq)]
pub enum Qualifier {
    /// A name: `Door`, `Door.7`, `Sheet.12`, `'Left-Door'`, `ThePage`, `TheDoc`, `Pages[Site-2]`, `Styles`.
    Path(Vec<Segment>),
    /// A call that returns a sheet: `LISTSHEETREF(2)!Width`.
    Call {
        /// The name as written.
        name: Arc<str>,
        /// The argument slots, as in [`Call::args`].
        args: Vec<Option<Expr>>,
    },
}
}
