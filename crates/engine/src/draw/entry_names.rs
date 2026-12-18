//! Quotes round a shape's name that a formula does not need are dropped when the formula is entered (owner ruling Q-NAMEQUOTES (a), 2026-12-06; the
//! reference shows `='Step.3'!Width`, typed, as `=Step.3!Width`, census answer).
//!
//! A name in single quotes that begins a sheet qualifier (`'X'!`, `'X'.7!`) is written `X` when all of these hold:
//!
//! * the parser reads `X` bare as that one name: letters, digits, underscores and the other characters a name may hold without quotes, among them the point
//!   and the space (`Step.3`, `Big disc`, `Big disc.8`), with no space at either end, and, where it is the whole qualifier, no number after it;
//! * the word is not one that means something of its own (`Sheet`, `Pages`, `Masters`, `Styles`, `ThePage`, `TheDoc`, `TRUE`, `FALSE`) and names no function and no section;
//! * on the sheet whose cell is written, the reference with the quotes reads a shape and without them reads the same shape, as the evaluator finds them;
//! * the whole formula without them still has the references it had: a name with spaces runs back to the start of the formula or the last operator, so a word operator or another
//!   word before it would make it part of the name (`Width GT 'Big disc'!Width`), and then every quote stays.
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
use diacraft_formula::{
    CellRef, Expr, Formula, Qualifier, QuotedQualifier, RefSpan, Segment, parse, parse_with_budget, quoted_qualifiers, reference_spans,
};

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
        if !bare.is_parsed() || !same_references(&typed.source, &text) {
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

/// The parts the parser makes of `name` written bare before a `!`, when it reads it as that one name: its parts, joined by points, are `name`, none has an index, and nothing else
/// comes out of it (a space at an end, a word operator, a call, a second qualifier all make another tree).
fn bare_segments(name: &str) -> Option<Vec<Segment>> {
    if name.contains('\'') {
        return None;
    }
    let Ok(Expr::Ref(read)) = parse(&format!("{name}!{ANY_CELL}")).ast else { return None };
    let [Qualifier::Path(segments)] = read.qualifiers.as_slice() else { return None };
    let fits = segments.iter().all(|segment| segment.index.is_none()) && name.split('.').eq(segments.iter().map(|segment| &*segment.name));
    fits.then(|| segments.clone())
}

/// Whether `rewritten` has the references `typed` has: as many, each the same text once the quotes are left out. A reference that was a name in quotes and is now bare is the
/// same reference; one that has taken in the words before it, or been split, is not.
fn same_references(typed: &str, rewritten: &str) -> bool {
    let (Ok(before), Ok(after)) = (reference_spans(typed), reference_spans(rewritten)) else { return false };
    let plain = |text: &str, span: &RefSpan| text.get(span.start..span.end).map(|read| read.replace('\'', ""));
    before.len() == after.len()
        && before.iter().zip(&after).all(|(old, new)| {
            let (old, new) = (plain(typed, old), plain(rewritten, new));
            old.is_some() && old == new
        })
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
    fn a_name_is_read_bare_when_the_parser_reads_it_back_as_that_one_name() {
        let read = |name: &str| bare_segments(name).map(|s| s.iter().map(|s| s.name.to_string()).collect::<Vec<_>>());
        assert_eq!(read("Door"), Some(vec!["Door".to_owned()]));
        assert_eq!(read("Step.3"), Some(vec!["Step".to_owned(), "3".to_owned()]));
        assert_eq!(read("Tür_2.07"), Some(vec!["Tür_2".to_owned(), "07".to_owned()]));
        // A name with spaces and points is one name before a `!`.
        assert_eq!(read("Left Door"), Some(vec!["Left Door".to_owned()]));
        assert_eq!(read("Big disc.8"), Some(vec!["Big disc".to_owned(), "8".to_owned()]));
        assert_eq!(read("A.B"), Some(vec!["A".to_owned(), "B".to_owned()]));
        assert_eq!(read("Step.3.4").map(|parts| parts.join(".")), Some("Step.3.4".to_owned()));
        assert_eq!(read("a@b"), Some(vec!["a@b".to_owned()]));
        for needs_quotes in ["Left-Door", "Door ", " Door", "3D", "a!b", "x[1]", "it's", "F(1)", "1+2", "On/Off", "a GT b", ""] {
            assert_eq!(read(needs_quotes), None, "{needs_quotes}");
        }
    }

    #[test]
    fn the_references_of_a_formula_are_the_same_where_only_quotes_were_dropped() {
        assert!(same_references("'Big disc'!Width+1", "Big disc!Width+1"));
        assert!(same_references("Width + 'Step.3'!Width", "Width + Step.3!Width"));
        // The name takes in the word before it, and the formula has one reference where it had two.
        assert!(!same_references("Width GT 'Big disc'!Width", "Width GT Big disc!Width"));
        // A text that does not parse has no references to compare.
        assert!(!same_references("'Big disc'!Width", "Big disc!"));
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
