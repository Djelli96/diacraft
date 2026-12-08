//! Quotes round a shape's name that a formula does not need are dropped when the formula is entered (owner ruling Q-NAMEQUOTES (a), 2026-12-06; the
//! reference shows `='Step.3'!Width`, typed, as `=Step.3!Width`, census answer).
//!
//! A name in single quotes that begins a sheet qualifier (`'X'!`, `'X'.7!`) is written `X` when all of these hold:
//!
//! * the parser reads `X` bare: letters, digits and underscores, not starting with a digit, and, where the name is the whole qualifier, such a word, a point and digits (`Step.3`);
//! * the word is not one that means something of its own (`Sheet`, `Pages`, `Masters`, `Styles`, `ThePage`, `TheDoc`, `TRUE`, `FALSE`) and names no function and no section;
//! * on the sheet whose cell is written, the reference with the quotes reads a shape and without them reads the same shape, as the evaluator finds them.
//!
//! Every other character of the formula stays as typed. **Only an entry is rewritten**: `sheet.set_cell` and `sheet.set_cells`, which the ShapeSheet window and its formula bar send
//! ([`super::sheet::apply_entered`]). A formula read from a file is kept as the file holds it, and so is one a command writes of itself.
//!
//! **Cost.** A text with no `'` and `!` is not read again. One locator serves all the writes of a call, so the names of a level are listed once. Its work is bounded by a budget of
//! its own, past which the quotes stay: an entry is never refused for them.

use std::collections::HashSet;
use std::sync::{Arc, OnceLock};

use diacraft_calc::{Budget, EvalCtx, EvalOptions, Locator, function_names};
use diacraft_doc::{Document, SECTION_SPELLINGS, SheetRef};
use diacraft_formula::{CellRef, Expr, Formula, Qualifier, QuotedQualifier, Segment, parse, parse_with_budget, quoted_qualifiers};

/// The words a qualifier reads as something other than the name of a shape, in any letter case.
const WORDS: [&str; 8] = ["Sheet", "Pages", "Masters", "Styles", "ThePage", "TheDoc", "TRUE", "FALSE"];

/// A cell every sheet can be asked for: only the sheet a reference finds is looked at.
const ANY_CELL: &str = "Width";

/// The context a call's entries are read in.
pub(super) fn context() -> EvalCtx {
    EvalCtx::new(EvalOptions::default(), Budget::default())
}

/// The reader of the entries of one call.
pub(super) struct Entered<'d, 'c> {
    locator: Locator<'d, 'c>,
}

impl<'d, 'c> Entered<'d, 'c> {
    /// A reader of entries into the cells of `doc`, as it is before the call writes.
    pub(super) fn new(doc: &'d Document, ctx: &'c mut EvalCtx) -> Entered<'d, 'c> {
        Entered { locator: Locator::new(doc, ctx) }
    }

    /// The formula `typed` into a cell of `sheet` as it is kept: with the quotes it does not need dropped. `nodes_left` is what the call has left of its parts of
    /// formulas once `typed` is counted: a name without its quotes may be two parts where it was one, and the quotes stay where the formula then no longer fits.
    pub(super) fn formula(&mut self, sheet: &SheetRef, typed: Arc<Formula>, nodes_left: &mut usize) -> Arc<Formula> {
        let Some(text) = self.text(sheet, &typed.source) else { return typed };
        let room = nodes_left.saturating_add(typed.node_count());
        let bare = parse_with_budget(&text, room);
        if !bare.is_parsed() {
            return typed;
        }
        *nodes_left = room.saturating_sub(bare.node_count());
        Arc::new(bare)
    }

    /// The text of `source` with the quotes it does not need dropped; `None` when it keeps them all.
    fn text(&mut self, sheet: &SheetRef, source: &str) -> Option<String> {
        if !source.contains('\'') || !source.contains('!') {
            return None;
        }
        let mut out = String::new();
        let mut copied = 0_usize;
        for quoted in quoted_qualifiers(source).ok()? {
            let Some(name) = self.needless(sheet, &quoted) else { continue };
            out.push_str(source.get(copied..quoted.name.start)?);
            out.push_str(&name);
            copied = quoted.name.end;
        }
        if copied == 0 {
            return None;
        }
        out.push_str(source.get(copied..)?);
        Some(out)
    }

    /// The name inside the quotes of `quoted`, when it needs none in a cell of `sheet`.
    fn needless(&mut self, sheet: &SheetRef, quoted: &QuotedQualifier) -> Option<Arc<str>> {
        let (last, before) = quoted.chain.split_last()?;
        let Qualifier::Path(part) = last else { return None };
        let (first, after) = part.split_first()?;
        if first.index.is_some() || after.len() > 1 || after.iter().any(|s| s.index.is_some()) {
            return None;
        }
        let mut bare = bare_segments(&first.name)?;
        // A name that is a word, a point and digits is the whole qualifier: with a number after it, it would read as three parts.
        if bare.len() > 1 && !after.is_empty() {
            return None;
        }
        if bare.first().is_none_or(|word| reserved(&word.name)) {
            return None;
        }
        bare.extend_from_slice(after);
        let with_quotes = self.sheet_read(sheet, quoted.chain.clone())?;
        if !matches!(with_quotes, SheetRef::Shape(_)) {
            return None;
        }
        let mut chain = before.to_vec();
        chain.push(Qualifier::Path(bare));
        (self.sheet_read(sheet, chain)? == with_quotes).then(|| Arc::clone(&first.name))
    }

    /// The sheet the qualifiers `chain` name in a formula on `sheet`.
    fn sheet_read(&mut self, sheet: &SheetRef, chain: Vec<Qualifier>) -> Option<SheetRef> {
        let reference = CellRef { qualifiers: chain, path: vec![Segment::new(ANY_CELL)] };
        self.locator.locate(sheet, &reference).map(|(found, _)| found)
    }
}

/// The parts the parser makes of `name` written bare before a `!`, when it reads it as that name: one word, or a word, a point and digits.
fn bare_segments(name: &str) -> Option<Vec<Segment>> {
    if name.contains('\'') {
        return None;
    }
    let Ok(Expr::Ref(read)) = parse(&format!("{name}!{ANY_CELL}")).ast else { return None };
    let [Qualifier::Path(segments)] = read.qualifiers.as_slice() else { return None };
    let fits = match segments.as_slice() {
        [one] => one.index.is_none() && *one.name == *name,
        [word, number] => {
            word.index.is_none()
                && number.index.is_none()
                && number.name.bytes().all(|b| b.is_ascii_digit())
                && name.strip_prefix(&*word.name).and_then(|rest| rest.strip_prefix('.')) == Some(&*number.name)
        }
        _ => false,
    };
    fits.then(|| segments.clone())
}

/// Whether `word` means something of its own before a `!`, or is the name of a function or of a section: its quotes stay.
fn reserved(word: &str) -> bool {
    static FUNCTIONS: OnceLock<HashSet<String>> = OnceLock::new();
    let functions = FUNCTIONS.get_or_init(|| function_names().into_iter().map(str::to_ascii_uppercase).collect());
    let geometry = word
        .get(.."Geometry".len())
        .is_some_and(|head| head.eq_ignore_ascii_case("Geometry") && word.bytes().skip(head.len()).all(|b| b.is_ascii_digit()));
    geometry
        || WORDS.iter().any(|w| word.eq_ignore_ascii_case(w))
        || SECTION_SPELLINGS.iter().any(|(spelling, element)| word.eq_ignore_ascii_case(spelling) || word.eq_ignore_ascii_case(element))
        || functions.contains(&word.to_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use diacraft_doc::{Owner, ShapeRef};
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

    #[test]
    fn a_name_is_read_bare_as_one_word_or_as_a_word_a_point_and_digits() {
        let read = |name: &str| bare_segments(name).map(|s| s.iter().map(|s| s.name.to_string()).collect::<Vec<_>>());
        assert_eq!(read("Door"), Some(vec!["Door".to_owned()]));
        assert_eq!(read("Step.3"), Some(vec!["Step".to_owned(), "3".to_owned()]));
        assert_eq!(read("Tür_2.07"), Some(vec!["Tür_2".to_owned(), "07".to_owned()]));
        for needs_quotes in ["Left-Door", "Left Door", "Door ", " Door", "3D", "A.B", "Step.3.4", "Step.3a", "a!b", "x[1]", "it's", "F(1)", "1+2", ""]
        {
            assert_eq!(read(needs_quotes), None, "{needs_quotes}");
        }
    }

    #[test]
    fn words_of_their_own_functions_and_sections_keep_their_quotes() {
        for word in [
            "Sheet",
            "thepage",
            "TheDoc",
            "STYLES",
            "Pages",
            "Masters",
            "true",
            "False",
            "Sum",
            "GUARD",
            "User",
            "prop",
            "Char",
            "Character",
            "Geometry",
            "geometry12",
        ] {
            assert!(reserved(word), "{word}");
        }
        for word in ["Door", "Step", "Rectangle", "Geometrya", "Geo", "Sheets", "Left_Door"] {
            assert!(!reserved(word), "{word}");
        }
    }

    #[test]
    fn the_quotes_stay_where_the_bare_name_no_longer_fits_the_parts_the_call_has_left() {
        let page = PageBuilder::new().shape(ShapeBuilder::new(1).named("Step.3", "Step.3")).shape(ShapeBuilder::new(2).named("Probe", "Probe"));
        let doc = DocBuilder::new().page(1, page).build();
        let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 1));
        let mut ctx = context();
        let mut entered = Entered::new(&doc, &mut ctx);
        let typed = Arc::new(parse("'Step.3'!Width"));
        // A name without its quotes is one part more: with none left to give, the formula is kept as typed.
        let mut left = 0;
        assert_eq!(&*entered.formula(&sheet, Arc::clone(&typed), &mut left).source, "'Step.3'!Width");
        assert_eq!(left, 0);
        let mut left = 1;
        assert_eq!(&*entered.formula(&sheet, typed, &mut left).source, "Step.3!Width");
        assert_eq!(left, 0, "the part it took");
    }
}
