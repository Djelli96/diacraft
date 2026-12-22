//! The content check: what "the same content" means for two packages, as one comparison that a format's crate configures with its lists
//! (the native format's design, section 4.3).
//!
//! The question it answers is whether two packages say the same thing, not whether they are the same bytes. A program that writes a
//! package again may change what has no meaning in the format (the spacing of its XML, the order of its attributes, the prefixes it
//! gives its namespaces, how it compresses an entry) and must change nothing else. **The check never calls two different contents the
//! same**: every rule below that lets two spellings pass has a planted difference in `tests/it/canon.rs` that it still catches, and a
//! rule that cannot be shown to keep one is not here.
//!
//! # The rules
//!
//! **Package level** ([`compare_entries`]):
//! * The same set of part names, folded by ASCII case when the format says so (OPC part names), exactly when it does not (OpenDocument
//!   entry names). A name on one side only is [`Found::MissingPart`] or [`Found::ExtraPart`].
//! * A part the caller says is XML is compared by the XML rules when it parses on both sides; every other part, and one meant as XML
//!   that does not parse on either side, is compared byte for byte ([`Found::Bytes`]). A part too large or too deep for the XML limits is
//!   an error, not a verdict: the check cannot say anything about it.
//! * The order of the entries is ignored, and so is everything about how they are stored: that is not in the entries a caller gives.
//! * A part on one side only that is of a kind [`Rules::parts_absent_when_empty`] names (an [`EmptyPart`]: OPC's relationships parts, by their name), whose
//!   root is that kind's and holds nothing, is the same as no part. Any other part is a part whatever its root holds, and so is one that holds anything,
//!   does not parse or is larger than [`MAX_EMPTY_PART_BYTES`]: the missing or extra part it is.
//!
//! **XML parts**:
//! * Ignored: the XML declaration, anything outside the root element, comments anywhere (so that `a<!--x-->b` is `ab`), and every
//!   namespace declaration. Compared: processing instructions inside the root, because a program may act on them.
//! * Names are compared as (namespace URI, local name). An unprefixed element is in the default namespace and an unprefixed attribute
//!   in none. A prefix nothing binds is itself the name: `a:x` is not `b:x`, and is not the `x` of any namespace. **The nearest declaration
//!   decides, as XML Namespaces 1.0 says, wherever a rule reads a name** (an element, a child a rule lists, the root of an empty part and its
//!   children, the container of the free names): `xmlns=""` puts the element and its unprefixed descendants in no namespace until a
//!   declaration binds the default again (an element's own `xmlns=""` was read, where a rule read a child's name, as no declaration).
//! * **A part that breaks a constraint of XML Namespaces 1.0 is compared as bytes**, as a part that does not parse is (`breaks_namespaces`): a
//!   prefix declared empty, `xml` bound to another namespace or its namespace to another prefix or as the default, `xmlns` declared or its
//!   namespace bound, an element of the prefix `xmlns`, and a name that is no qualified name (`:x`, `x:`, `a:b:c`). The readers of the formats
//!   read each of these each its own way, so no reading of the check could be the same as all of them; such a part is the same content as
//!   another only when it has the same bytes. A prefix that nothing binds is not one of these: it is the name as written (above).
//! * Attributes are a set, by their names. Two that name one thing under different prefixes (which XML Namespaces 1.0 does not allow, and
//!   the parser does not see) are compared **in the order written**: a reader takes the first, so another order is another reading
//!   (they were compared as a list sorted by value, and two documents that swapped the values were the same).
//! * Attribute values are text, as the parser gives them. **The exception is a number**, and only in an attribute [`Rules::numbers`]
//!   lists: two values that each read whole as a decimal number and a unit are equal when the numbers are the same `f64` and the units the
//!   same ([`same_number`]). Anywhere else `007` and `7` differ.
//! * Text is compared after CDATA, references and entities are resolved, and adjacent runs (across a comment) are joined. Blank text
//!   is ignored only in an element that has a child (an element or an instruction) and no text that is not blank, and that
//!   [`Rules::exact_text`] does not name; `xml:space` is not read (every part of a package of one format may carry it on its root).
//! * In an element [`Rules::paragraphs`] names, white space follows ODF's paragraph rules (odg-styles R24) as the drawing reader reads
//!   them: a run of white space is one space, the first of the paragraph is dropped, and so is a run at its end that lays the file out (it
//!   holds a tab, a line feed or a carriage return; a run of spaces alone there is a space of the text), and `text:s` with `text:c` stands
//!   for that many spaces, counted and never written out. It is a stricter reading than ODF's: it does not collapse across a mark or an
//!   element, so it never joins two paragraphs that differ, and may keep apart two that ODF joins.
//! * Children are compared in order, except the siblings [`Rules::keyed`] names: those are compared as a set by their key, sorted
//!   (`O(n log n)`), the order among them and against the rest ignored. Equal keys are compared in the order written.
//! * **The children that are not keyed are set side by side by what they are, and not by the place they stand in**: see "What a difference is" below, and `align.rs`.
//! * **A part named in [`Rules::doctype_parts`] may begin with one DOCTYPE that holds only an external id** (and no internal subset), which is read and left out: the manifest of an
//!   OpenDocument package, as old OpenOffice.org writers wrote it. The DOCTYPE is no content, and a part that has one is read as one that has none. Any other DTD is refused as ever, and
//!   the part is then compared as bytes.
//! * A child that [`Rules::absent_when_empty`] names and that holds nothing (no attribute, no child element, no instruction, no text but white space)
//!   is left out of its parent: an empty container is the same as an absent one. Every copy of the name among the siblings must be empty for any to
//!   go, and the rule does not apply inside a paragraph element or to a keyed one. The blank text around it is read while it still stands, as spacing
//!   between children: `<a> <e/> </a>` is `<a/>`, and is not `<a> </a>` (blank text with no child beside it is content). A format that lists none is as before.
//!   [`Rules::absent_when_empty_under`] is the same rule for a child only under the parents its entries name ([`EmptyUnder`]): under any other element an empty
//!   one is the element it is.
//! * Under a parent [`Rules::unordered`] names, the children of its set are compared in the set's order, each name's copies in the order written, in the
//!   places they had among the parent's items: `<s><t/><x/></s>` is `<s><x/><t/></s>` when `t` and `x` are the set, `<s><x/><x/></s>` keeps its two `x` in
//!   their order, and a child outside the set keeps its place (`<s><t/><o/></s>` is not `<s><o/><t/></s>`).
//! * A child that [`Rules::placed`] names (a [`Placed`]) and that has no attribute for its place is read as having it, with the count of the children of its
//!   name before it: `<s><r/><r/></s>` is `<s><r i="0"/><r i="1"/></s>`. Which children are read so is the parent's kind's: all of them, none, or those with
//!   no name; a place that is written is compared as written (`01` is not `1`). A format that lists none is as before.
//!
//! * Attributes and elements of the namespaces [`Rules::ignored_when_extra`] names **count as nothing when only the second document has them**: what the first document
//!   holds of them must be in the second, with its value, and what only the second holds is no difference. **The comparison is oriented by it**: `count(a, b)` is not `count(b, a)` for a
//!   document that has such markup, and the first is the one the second became. They are left out of the hash that aligns children, and set apart from the keyed ones (an element of such a
//!   namespace is compared by the hash of its content, in order, apart from its siblings). A format that lists none is symmetric.
//! * An attribute that [`Rules::twinned`] names ([`Twin`]) **counts as nothing when only the second document has it, while its element holds the attribute it is the twin of with an equal
//!   value**: `xml:id="a"` beside `draw:id="a"` is ODF 1.2's way of saying what ODF 1.0 and 1.1 say by `draw:id` alone, so a program that writes the later version adds it.
//!   **Oriented as the above**: what the first document holds is in the second, with its value; what only the second holds, beside an equal twin, is no difference; the twin alone, or a twin
//!   of another value, is as any attribute. Such an attribute is left out of the hash that aligns children. A format that lists none is as before.
//! * [`Rules::free_names`] ([`FreeNames`]): the definitions of a container and the references to them are compared by what the definition says, and not by its name:
//!   a definition and the references to it that ask for its kind and family read as the content; **copies of one definition on one side count as one**, and **a reference from one
//!   definition to another is resolved to the content at the end of the chain**, a circle and a chain of more than [`MAX_CHAIN`] compared as written. A definition
//!   that has no match keeps its name and its references to what has none, and reads a reference to what has one as its content, so that a name that stands for a definition in one
//!   document and for none in the other is a difference.
//!
//! # What a difference is, and what is counted
//!
//! One difference is one of [`Found`], at one place. A child on one side only is one difference, whatever it holds. Children are
//! set side by side by what they are, so one added or taken-out child is one difference and not a shift of all the rest, and **every sibling after it is still compared, in
//! depth, with its own** (set side by side by place, the first child after an element put in was compared with the element, the second with the first, and so on,
//! and nothing inside them was looked at: a change planted deep in one of them was never seen). The common start and end of two lists of children, equal by a hash of each, are
//! matched at once. Of what lies between, each child is matched by **what it holds** (the same hash), then by **which thing it is** (its name and the attributes
//! [`Rules::identified_by`] lists), then by **what it is called** when its name is the only one of its kind in its list on each side (`align.rs`, which says why this is not an LCS: the count is
//! the same whichever document is first). Where the pairs are not in the same order in both lists the same children stand in another order: **one** [`Found::Order`], however many
//! cross. The children between two matched pairs that no key matched are set side by side by place (a replaced child is one difference), and what is left of one side is its own
//! (extra, missing). The hash only aligns: every pair it matches is compared in full, so it can never make two different contents the same. `count` is exact, and symmetric (`count(a, b) == count(b, a)`) under every rule but the one that orients the check
//! ([`Rules::ignored_when_extra`], above), which a format that lists nothing in it does not have; `shown` holds the first 200. The fuzz target `canon_compare` holds the
//! check to that law: symmetric without the rule, the same count with it where neither document declares its namespace, and oriented where it is planted.
//!
//! **A path** is element names and positions and nothing else: no attribute value, no key, no text, so no name a person chose can come
//! out of it (`/Pages[0]/Page[1]/Cell#3/@V`). `[i]` is the place among the element's items (its children that are not keyed, in order, and
//! its text and instructions), `#i` the place among its keyed children in the sorted order, `@name` an attribute. A path ends in `/...` past
//! 1,024 bytes, and a name in it is cut at 48 characters.
//!
//! # What it does not see
//!
//! Each is a reading of the design's section 4.3 that a person could want otherwise, kept and listed here so that none is a surprise:
//! * **A prefix used inside a value that a format does not list.** Namespace declarations are ignored, and a prefix that a value or a text
//!   names is the text it is, except in the attributes [`Rules::qnames`] lists: those are read through the namespaces in scope, so a
//!   prefix renamed passes, and one declared again as another namespace or no longer declared is a difference. A format lists the
//!   attributes whose values name prefixes (a schema `type`, the markup compatibility lists); one it has not listed is text.
//! * **`xml:space`** is an attribute like any other. It is not read as a rule, since every part of a VSDX package says `preserve` on its root
//!   and spacing between elements is not content there; the elements that do mix text with children are named in [`Rules::exact_text`].
//! * **Part names that a row names.** The set of parts folds case; a value that names a part (an `Override`'s `PartName`) is compared as
//!   written, so a part re-cased with a row for it is a difference there (never a false same).
//! * **Number spelling** is only for the attributes a format lists (`numbers`), and `-0` is not `0`.
//! * **A hash collision** cannot make two contents the same (see above); it can only name a difference otherwise (an `Order` for what is
//!   two changes), which the tests check by cutting the hash to no bits.
//! * **Blank text beside a child that counts as nothing** ([`Rules::ignored_children`], or of a namespace of [`Rules::ignored_when_extra`]) is
//!   spacing, as it is beside an empty container: the child stands in the tree as written, so `<a> <g/></a>` holds no text, and is not
//!   `<a> </a>` (blank text with no child beside it is content). A false difference, never a false same: reading such a child as absent would
//!   make a source written with indents (`<m>` and a line break around its only child that counts as nothing) differ from the same document
//!   written without them, which is the commoner case; only a rule that looks at both documents at once could have both.
//!
//! # What it costs, and the budget
//!
//! Linear in the parts' XML, `O(n log n)` in the siblings of one key set, in the children of one element that are set side by side (`align.rs`: two sorts of its children for each of
//! the keys it tries, the one the format lists and the others) and in the parts; counted in [`Work::canon_steps`] and [`Work::canon_bytes`]. **A list of more than [`MAX_ALIGNED`]
//! children between its matched start and end, on either side, is set side by side by place**, as every list was before, and counted in [`Work::canon_by_place`]: its count may then be
//! higher than the changes (an element put in shifts what follows it), and never lower. Each tree is built into a canonical form that borrows from the parsed tree, one part against its partner at a time;
//! the text of a paragraph is one string as long as the text. Recursion goes as deep as the parser's depth ceiling (512) and no deeper, on a
//! stack of 2 MiB.
//!
//! **The budget** ([`MAX_COMPARE_ITEMS`], [`MAX_COMPARE_BYTES`]) keeps a whole comparison under 2 GiB resident. Without it a pair of parts under
//! the parser's own limit (6 million items) held 3.4 to 3.9 GB, and a comparison of two packages held both inflated, up to 2 GiB, besides.
//! The parts of both sides together may hold 384 MiB (the largest real package is 173 MB), and a part may hold 2 million items on each side
//! (the largest real part has 1,481,648); a comparison past either is refused in words, before anything is read, with the part's name for
//! the items. A format's package reader is held to half of the bytes for each package (`diacraft-vsdx` does so). Measured at the budget, the
//! test profile at opt-level 1 (`tests/it/canon_scale.rs`, and `crates/vsdx/tests/it/canon.rs` for two whole packages): a part of
//! 1,999,999 items against its twin **1,023 MB** resident (the inputs are 28 MB), 14 steps for each element; 999,983 distinct keyed siblings
//! in two quasi-random orders **1,366 MB**, 2.6 steps for each `n log2 n`; two paragraphs of 190 MiB of text 1,333 MB with their strings;
//! two `.vsdx` packages of 192 MiB inflated each, with a page of 1,998,000 items, **1,435 MB** for the whole comparison, and with a page
//! of 180 MiB of text 771 MB. **The most measured is 1.44 GB**, so the figure to plan with is 1.5 GB, and 2 GiB holds at every limit.
//! 100,000 keyed siblings in a random order take 2.3 times the time of plain content of as many nodes, a million 3.5 times.
//!
//! **Qualified values** ([`Rules::qnames`]) are the one place where the canonical form can be longer than what it was made from: each prefix is
//! read as its namespace's URI. [`MAX_QUALIFIED_BYTES`] (16 MiB, on each side of a part) holds the expansion, charged token by token before it is
//! built; a prefix bound to a URI of 500,000 bytes and used 100,000 times (a value of 200 KB) would be 50 GB, and is refused in words
//! ([`CanonError::Values`]) at the 34th token, which `tests/it/canon_memory.rs` runs under `ulimit -v 3000000`.
//!
//! The trees and the canonical forms are built with ordinary allocation, as the parser's are, so on a machine with less than that an
//! allocation can still fail and abort. What the limits and the budget refuse is refused in words, before anything is built for it: a part
//! past a limit is refused before its partner is read, and `tests/it/canon_memory.rs` runs that under `ulimit -v 3000000`, with a
//! paragraph of 32 MiB beside it.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::HashMap;

use crate::limits::{XML_DEPTH_CEILING, XmlLimits};
use crate::work::Work;
use crate::xml::{self, El, Node, ParseOptions, XmlError};

mod align;
mod names;

/// The namespace `xml:` is bound to without a declaration.
pub const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
/// The namespace of the declarations themselves (`xmlns`), which XML Namespaces 1.0 lets no declaration bind.
pub const XMLNS_NAMESPACE: &str = "http://www.w3.org/2000/xmlns/";
/// Most differences a [`ContentDiff`] lists; the count goes on past it.
pub const MAX_SHOWN: usize = 200;
/// and what it holds is a few dozen bytes for each child on each side, so the cap keeps it small beside the trees; the part limits ([`MAX_COMPARE_ITEMS`]) are what bound a list in the end.
pub const MAX_ALIGNED: usize = 1 << 18;
/// Most items one part of a comparison may hold, on each side: elements, attributes, text runs and instructions, as the parser counts them. The
/// parser itself allows 6 million, and a pair at that holds about 3.9 GB; this is the part of that which a whole comparison can afford
/// (see "What it costs"). The largest real part measured is 1,481,648 items. A part past it is refused in words, naming it, before its pair
/// is built; the limit `limits.max_nodes` is lowered to this when it is higher.
pub const MAX_COMPARE_ITEMS: usize = 2_000_000;
/// Most bytes the parts of a comparison may hold together, both sides: 384 MiB. The largest real package inflates to 173 MB, so two of
/// those fit. Over it the comparison is refused before anything is read.
pub const MAX_COMPARE_BYTES: u64 = 384 * 1024 * 1024;
/// Most bytes the values of the attributes [`Rules::qnames`] lists may expand to, in one part on one side: a value names prefixes, and each is read
/// as its namespace's URI, so a prefix bound to a URI of a megabyte and used many times in a value of a few kilobytes would be built that many
/// times over. 16 MiB; a real value (`Ignorable`, `Requires`, `xsi:type`) is a few dozen bytes. Charged token by token before each is built, and
/// past it the comparison is refused in words ([`CanonError::Values`]).
pub const MAX_QUALIFIED_BYTES: u64 = 16 * 1024 * 1024;
/// Most characters of a part name a difference shows.
const MAX_PART_IN_DIFFERENCE: usize = 128;

/// The family a reference inside a definition asks for when it is the family of that definition (a style's parent is a style of its own family).
pub const SAME_FAMILY: &str = "\0";

/// Longest chain of definitions that name one another that is resolved: a definition whose references lead through more than this many others is compared as written.
pub const MAX_CHAIN: usize = 64;

/// Most a side's container of definitions may weigh (a bound on what its content is written out as, counted before anything is built for it): 64 MiB. A container past it has every
/// name of both documents compared as written, whichever document is first.
pub const MAX_NAMED_BYTES: u64 = 64 * 1024 * 1024;

/// The largest part [`Rules::parts_absent_when_empty`] reads to tell whether it holds nothing: 64 KiB, which a root with its declarations and a comment fits in
/// many times over. A larger part is a part (never the same as no part), so a part padded past it with white space is a difference, and nothing large is parsed
/// for the rule.
pub const MAX_EMPTY_PART_BYTES: usize = 64 * 1024;

/// The units a length or a percentage has in OpenDocument (odg-styles R17).
const LENGTH_UNITS: [&str; 7] = ["cm", "mm", "in", "pt", "pc", "px", "%"];


/// Opens a counted run of spaces in paragraph text, and `RUN_CLOSE` ends it: `RUN_OPEN`, the count in decimal, `RUN_CLOSE`. Neither can be in
/// any text a parser gives (XML 1.0 allows neither character, and a reference to one is refused), so no text spells a run.
const RUN_OPEN: char = '\u{1}';
const RUN_CLOSE: char = '\u{2}';
enum Txt<'a> {
    Plain(Cow<'a, str>),
    Para(String),
}

impl Txt<'_> {
    fn hash(&self) -> u64 {
    fn len(&self) -> usize {
        match self {
            Txt::Plain(s) => s.len(),
            Txt::Para(s) => s.len(),
        }
    }
}
enum Item<'a> {
    fn hash(&self) -> u64 {
        match self {
            Item::El(c) => c.hash,
            Item::Text(_, h) | Item::Pi(_, _, h) => *h,
        }
    }
}

/// The class of the elements that count as nothing when only the second document has them ([`Rules::ignored_when_extra`]): kept with the keyed elements, after all of them, and not keyed.
const QUIET: usize = usize::MAX;

/// An element or attribute name: a namespace URI (empty for none) and a local name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Name {
    pub ns: &'static str,
    pub local: &'static str,
}

/// Siblings compared as a set: the children named `child`, matched by the attributes `key`. A format's list gives each entry its source, in
/// a comment: the format's own statement that order has no meaning, or a measured fact.
#[derive(Debug, Clone, Copy)]
pub struct Keyed {
    pub child: Name,
    pub key: &'static [Name],
    /// How the text of a key is folded before two keys are compared: the way the format's own reader folds it, so that two siblings the
    /// reader takes for one thing are one key, and are compared in the order written (a reader that takes the first of them reads the other
    /// order differently).
    pub fold: KeyFold,
}

/// How a key is folded before it is compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyFold {
    /// As written.
    Exact,
    /// ASCII letters lowered: an extension in OPC's content types.
    AsciiCase,
    /// As OPC's reader folds the name of a part in a content types row: `%` escapes decoded when they decode to UTF-8 and hide no `/` or
    /// `\`, a slash put in front when there is none, ASCII letters lowered.
    PartName,
}

/// What the value of a [`Qualified`] attribute is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QKind {
    /// Names (`dcterms:W3CDTF`) separated by white space: each is its namespace and its local name, a name with no prefix in the default
    /// namespace in scope. A schema `type`; a markup compatibility `ProcessContent`.
    QNames,
    /// Prefixes separated by white space: each is its namespace. A markup compatibility `Ignorable`, `MustUnderstand` and a `Choice`'s
    /// `Requires`.
    Prefixes,
}

    /// ([`same_length`]: no `+`, no exponent, a unit of the length's list). An attribute in both this list and `numbers` is read as a length.
    /// parent is listed in [`Rules::absent_when_empty_under`].
    /// and one larger than [`MAX_EMPTY_PART_BYTES`] are compared as before (a missing or an extra part). A format lists a kind here only on a source that
    /// its value is no fact about the document (ODF's `office:version`: a writer says the one version it writes). The name is read through the
    /// here only on a ruling that says its text is no fact about the document (ODF's `meta:generator`: a writer says its own name). The same name under any other
    /// parent is the element it is.
    /// not keyed ([`MAX_ALIGNED`], `align.rs`), so that a page or a shape that changed, put in, taken out or written in another place is still matched with the page or the shape it is. A format
/// * **What it costs.** The container is weighed before anything is built for it ([`MAX_NAMED_BYTES`]; past it every name is compared as written, which reports more and never calls
    /// that is circular, or more than [`MAX_CHAIN`] definitions long, is compared as written, and so is every definition that reaches one.
/// What a reference asks for: a definition of the kind `element`, with the family `family` (`""` for a kind with none, or [`SAME_FAMILY`] in [`FreeNames::definition_references`]: the
/// A child whose place is an attribute that, when it is absent, is the count of the children of its name before it ([`Rules::placed`]; `IX` of a `Row`).
///
/// Under an element named `parent`, a child named `child` that has no attribute `place` is read as having it, with the number of children named `child` before it
/// in `parent` (counted whatever places those say) written in decimal; a place that is there is compared as written, so `01` and `+1` are not `1`. Which children are
/// read so depends on the **kind** of the parent, the value of its attribute `kind`, compared exactly: a kind in [`Placed::always`] reads every child so; one in
/// [`Placed::never`] none; any other kind (and a parent that says none) only a child with no attribute `named_by`, since a child that names itself is not found by its
/// place. A parent that no entry names and a child of another name or namespace are as written.
#[derive(Debug, Clone, Copy)]
pub struct Placed {
    pub parent: Name,
    /// The attribute of `parent` that says what kind of parent it is.
    pub kind: Name,
    pub child: Name,
    /// The attribute of `child` that names its place.
    pub place: Name,
    /// The attribute of `child` that names it, in the kinds that are neither of the two lists.
    pub named_by: Name,
    /// The kinds whose children are all found by their place.
    pub always: &'static [&'static str],
    /// The kinds whose children are never found by their place.
    pub never: &'static [&'static str],
}

/// One difference: the part, the place in it, and what was found there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    /// The part's name as the first package spells it (the second's for an extra part), cut to 128 characters.
    pub part: String,
    /// Element names and positions, from the root, with no value and no name a person chose. Empty for a part as a whole.
    pub path: String,
    pub found: Found,
}

    /// The first [`MAX_SHOWN`] differences, in the order the parts (by name) and the documents give them.
/// Why a comparison is refused: a part past the limits or the budget, or parts too large between them. A refusal is words and a class, never an
/// abort; the check cannot say anything of what it did not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CanonError {
    /// The XML of a part is past a limit (depth, items, an attribute): the part, as a difference would show its name, and the limit.
    Xml { part: String, error: XmlError },
    /// The parts of the two sides together hold more bytes than the budget ([`MAX_COMPARE_BYTES`]).
    TooLarge { bytes: u64, limit: u64 },
    /// The values of a part that name prefixes expand to more than [`MAX_QUALIFIED_BYTES`] on one side: the part, as a difference would show its
    /// name, and the limit.
    Values { part: String, limit: u64 },
}

/// A part of a package, as the check sees it.
#[derive(Debug, Clone, Copy)]
pub struct Entry<'a> {
    pub name: &'a str,
    /// Whether the part is meant as XML (the format's content types or its own list say so).
    pub xml: bool,
    pub bytes: &'a [u8],
}

/// Compares two sets of parts by the rules above. `fold_case` folds ASCII case in the part names. `limits` bound the XML of each part (and
/// An element of a keyed set, with its key (the value of each key attribute, or none).
#[derive(Debug)]
struct KeyedEl<'a> {
    class: usize,
    key: Vec<Option<Val<'a>>>,
    key_bytes: usize,
    el: Canon<'a>,
}

struct Canon<'a> {
    name: QName<'a>,
    attrs: Vec<CAttr<'a>>,
    items: Vec<Item<'a>>,
    keyed: Vec<KeyedEl<'a>>,
    hash: u64,
/// What the builder knows while it goes down the tree.
#[derive(Clone, Copy)]
struct Ctx {
    in_para: bool,
}

struct Builder<'r, 'a, 'w> {
    qualified: u64,
    work: &'w mut Work,
    breaks: bool,
}
    fn new(rules: &'r Rules, work: &'w mut Work) -> Builder<'r, 'a, 'w> {
    fn with_naming(rules: &'r Rules, work: &'w mut Work, naming: Option<names::Naming<'a>>) -> Builder<'r, 'a, 'w> {
    fn bind(&mut self, el: &'a El) -> Vec<&'a str> {
    fn unbind(&mut self, bound: Vec<&'a str>) {
    fn steps(&mut self, n: usize) {
        Work::add(&mut self.work.canon_steps, n);
    }

    fn bytes(&mut self, n: usize) {
    fn expand_with(&self, el: &'a El, name: &'a str) -> QName<'a> {
    fn expand(&self, name: &'a str, attribute: bool) -> QName<'a> {
            // An attribute the format says counts as nothing (the `office:version`) is no part of what the element is compared by.
    fn build(&mut self, el: &'a El, ctx: Ctx, depth: usize) -> Result<Canon<'a>, Refusal> {
    #[allow(clippy::type_complexity)] // the two lists a canonical element holds, named where they are made
    fn children(&mut self, el: &'a El, name: QName<'a>, ctx: Ctx, depth: usize) -> Result<(Vec<Item<'a>>, Vec<KeyedEl<'a>>), Refusal> {
    /// Children of an element that is not a paragraph: blank text between children is ignored when the element holds no other text.
    fn plain(
        let Parent { name, placing } = parent;
        let drop_blank = has_child && !has_text && !exact;
        // The children [`Rules::absent_when_empty`] names: where each empty one stands among the items (`voids`, a place each, in order), and the names of those that
        // hold something (at most one for each name of the list).
        let (mut voids, mut solid): (Vec<usize>, Vec<QName<'a>>) = (Vec::new(), Vec::new());
        // The children of the name [`Rules::placed`] gives so far.
        let mut rows = 0usize;
                    self.bytes(t.len());
                    let txt = Txt::Plain(t);
                    let h = txt.hash();
                    items.push(Item::Text(txt, h));
                }
                Seg::El(e) => {
                    // The container's children were built, with the names of the definitions read, before the walk began ([`names::resolve`]).
                    let prebuilt = if depth == 1 { self.naming.as_mut().and_then(|n| n.next_child(self.rules.free_names, name)) } else { None };
                    // A child that counts as nothing under this parent (the generator) is not read, but for whether it breaks a constraint of XML Namespaces 1.0: a
                    // part that does is bytes, wherever the break stands.
                    if self.is_ignored_child(name, e) {
                        self.steps(1);
                        self.breaks |= breaks_namespaces(e, self.work);
                        continue;
                            self.steps(1);
                            continue;
                        }
                        None => self.build(e, ctx, depth + 1)?,
                    };
                    if let Some(placing) = placing
                        && c.name.is(&placing.rule.child)
                    {
                        c = self.place_in_order(c, placing, rows);
                        rows += 1;
                    let listed = !ctx.in_para
                        && (self.rules.absent_when_empty.iter().any(|n| c.name.is(n))
                            || self.rules.absent_when_empty_under.iter().any(|u| name.is(&u.parent) && u.children.iter().any(|n| c.name.is(n))));
                    let (name, at) = (c.name, items.len());
                    let void = listed && self.holds_nothing(e, name);
                    self.place(c, items, keyed);
                    if listed {
                        if !void {
                            if !solid.contains(&name) {
                                solid.push(name);
                            }
                        } else if items.len() > at {
                            voids.push(at);
                        }
                    }
                }
                Seg::Pi(target, data) => items.push(pi(target, data)),
            }
        }
        // Left out once every copy of a name is known: an empty one beside a full one of its name stays.
        voids.retain(|at| matches!(items.get(*at), Some(Item::El(c)) if !solid.contains(&c.name)));
        if !voids.is_empty() {
            self.steps(index);
        }
        if let Some(rule) = self.rules.unordered.iter().find(|u| name.is(&u.parent)) {
            self.reorder(items, rule.children);
        }
        Ok(())
    }

    fn holds_nothing(&mut self, e: &'a El, name: QName<'a>) -> bool {
                    // A child that counts as nothing under this parent holds nothing (the generator), read through the declarations of `e` and of the document.
fn seal<'a>(name: QName<'a>, attrs: Vec<CAttr<'a>>, items: Vec<Item<'a>>, keyed: Vec<KeyedEl<'a>>) -> Canon<'a> {
#[derive(Clone, Copy)]
enum Mark {
    /// `local[i]`: the `i`th item of its parent.
    Item,
    /// `local#i`: the `i`th keyed child of its parent.
    Keyed,
    /// `/@local`.
    Attr,
}

#[derive(Clone, Copy)]
struct PathSeg<'t> {
    local: &'t str,
    mark: Mark,
    index: usize,
}

    a_partner: &'p [Option<usize>],
    /// For each child of the second list, whether it is matched.
    b_matched: &'p [bool],
}

struct Cmp<'t, 'w> {
    sink: &'w mut Sink,
    path: Vec<PathSeg<'t>>,
    work: &'w mut Work,
    rules: &'w Rules,
    fn element(&mut self, a: &Canon<'t>, b: &Canon<'t>, seg: PathSeg<'t>) {
impl CanonError {
    /// The class word: the XML error's (`xml_too_complex`), or `package_too_large`.
    pub fn class(&self) -> &'static str {
        match self {
            CanonError::Xml { error, .. } => error.class(),
            CanonError::TooLarge { .. } => "package_too_large",
            CanonError::Values { .. } => "xml_too_complex",
        }
    }
}

impl std::fmt::Display for CanonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CanonError::Xml { part, error } => write!(f, "\"{}\": {error}", part.escape_debug()),
            CanonError::TooLarge { bytes, limit } => {
                write!(f, "the parts to compare are {bytes} bytes together, larger than the {limit} bytes a comparison holds")
            }
            CanonError::Values { part, limit } => {
                write!(f, "\"{}\": the values that name namespace prefixes expand to more than {limit} bytes", part.escape_debug())
            }
        }
    }
}

impl std::error::Error for CanonError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CanonError::Xml { error, .. } => Some(error),
            CanonError::TooLarge { .. } | CanonError::Values { .. } => None,
        }
    }
}

enum Refusal {
/// its items are held to [`MAX_COMPARE_ITEMS`]). An error is a part the XML limits refuse on either side, named, or parts past the byte budget
/// ([`MAX_COMPARE_BYTES`]); a part that does not parse is compared as bytes.
pub fn compare_entries(
    a: &[Entry<'_>],
    b: &[Entry<'_>],
    fold_case: bool,
    rules: &Rules,
    limits: &XmlLimits,
    work: &mut Work,
) -> Result<ContentDiff, CanonError> {
    let bytes: u64 = a.iter().chain(b).fold(0u64, |sum, e| sum.saturating_add(e.bytes.len() as u64));
    if bytes > MAX_COMPARE_BYTES {
        return Err(CanonError::TooLarge { bytes, limit: MAX_COMPARE_BYTES });
    }
    let limits = &XmlLimits { max_nodes: limits.max_nodes.min(MAX_COMPARE_ITEMS), ..limits.clone() };
    let mut sink = Sink::default();
    let ka = sorted_names(a, fold_case, work);
    let kb = sorted_names(b, fold_case, work);
    let (mut i, mut j) = (0, 0);
    loop {
        match (ka.get(i), kb.get(j)) {
            (None, None) => break,
            (Some((_, x)), None) => {
                one_side(a.get(*x), Found::MissingPart, rules, limits, work, &mut sink);
                i += 1;
            }
            (None, Some((_, y))) => {
                one_side(b.get(*y), Found::ExtraPart, rules, limits, work, &mut sink);
                j += 1;
            }
            (Some((nx, x)), Some((ny, y))) => {
                work.canon_steps = work.canon_steps.saturating_add(1);
                match cmp_counted(nx, ny, work) {
                    Ordering::Less => {
                        one_side(a.get(*x), Found::MissingPart, rules, limits, work, &mut sink);
                        i += 1;
                    }
                    Ordering::Greater => {
                        one_side(b.get(*y), Found::ExtraPart, rules, limits, work, &mut sink);
                        j += 1;
                    }
                    Ordering::Equal => {
                        if let (Some(ea), Some(eb)) = (a.get(*x), b.get(*y)) {
                            compare_pair(ea, eb, rules, limits, work, &mut sink).map_err(|refusal| match refusal {
                                Refusal::Xml(error) => CanonError::Xml { part: sink.part.clone(), error },
                                Refusal::Values => CanonError::Values { part: sink.part.clone(), limit: MAX_QUALIFIED_BYTES },
                            })?;
                        }
                        i += 1;
                        j += 1;
                    }
                }
            }
        }
    }
    Ok(ContentDiff { shown: sink.shown, count: sink.count })
}

/// Whether `a` and `b` are the same number with the same unit: each reads whole as `[+-]digits[.digits][e[+-]digits]` and then nothing, `%` or
/// ASCII letters; the numbers are the same finite `f64`, and the units the same text.
///
/// Decided, each with a test: `1.50` is `1.5` and `15E-1` is `1.5`; `2cm` is not `20mm`; `.5` and `5.` are not numbers, so they are text; a
/// number that reads as infinity, or as zero though it has a digit that is not zero, is not read (it is text); `-0` is not `0`, since a
/// sign is content until a writer is shown to respell it; and `007` is `7` here, so the caller must list only attributes that hold numbers.
pub fn same_number(a: &str, b: &str) -> bool {
    match (read_number(a, false), read_number(b, false)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// Whether `a` and `b` are the same length as OpenDocument reads one (odg-styles): a signed decimal number, **a `-` and no `+`**,
/// digits and optionally a point and digits, **no exponent**, **directly followed by a unit** of `cm`, `mm`, `in`, `pt`, `pc`, `px` or `%`,
/// in that case. What does not read so is text, and text is only the same as itself, so `+0.1cm` is not `0.1cm`, `1e-1cm` is not `0.1cm` and
/// `2.5e0cm` is not `2.5cm`: the standard defines none of them, and a reader sends them to its default. The numbers are compared as
/// [`same_number`] compares them (the same finite `f64`, `-0` not `0`) and the units must be the same.
pub fn same_length(a: &str, b: &str) -> bool {
    match (read_number(a, true), read_number(b, true)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

// ------------------------------------------------------------------------------------------------------------------------- numbers

/// The number and the unit `s` reads as, or none: see [`same_number`], and [`same_length`] when `strict`. The number is its `f64` bits, so
/// that `-0` and `0` differ.
fn read_number(s: &str, strict: bool) -> Option<(u64, &str)> {
    let b = s.as_bytes();
    let signs: &[u8] = if strict { b"-" } else { b"+-" };
    let mut i = usize::from(b.first().is_some_and(|c| signs.contains(c)));
    let digits = |from: usize| b.get(from..).map_or(0, |rest| rest.iter().take_while(|c| c.is_ascii_digit()).count());
    let whole = digits(i);
    if whole == 0 {
        return None;
    }
    let mut nonzero = b.get(i..i + whole)?.iter().any(|&c| c != b'0');
    i += whole;
    if b.get(i) == Some(&b'.') {
        let fraction = digits(i + 1);
        if fraction > 0 {
            nonzero |= b.get(i + 1..i + 1 + fraction)?.iter().any(|&c| c != b'0');
            i += 1 + fraction;
        }
    }
    if !strict && matches!(b.get(i), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(b.get(i + 1), Some(b'+' | b'-')));
        let exponent = digits(i + 1 + sign);
        if exponent > 0 {
            i += 1 + sign + exponent;
        }
    }
    let unit = s.get(i..)?;
    let unit_ok = if strict { LENGTH_UNITS.contains(&unit) } else { unit.is_empty() || unit == "%" || unit.bytes().all(|c| c.is_ascii_alphabetic()) };
    if !unit_ok {
        return None;
    }
    let value: f64 = s.get(..i)?.parse().ok()?;
    // Infinity is no number, and a nonzero decimal that underflows to zero would be the same as zero: both stay text.
    if !value.is_finite() || (value == 0.0 && nonzero) {
        return None;
    }
    Some((value.to_bits(), unit))
}

// ------------------------------------------------------------------------------------------------------------------------ the hash

/// A 64-bit hash that only aligns children: FNV-1a over bytes and lengths, mixed once at the end. Never evidence that two things are the same.
    fn byte(&mut self, b: u8) {
    fn u64(&mut self, v: u64) {
        for b in v.to_le_bytes() {
            self.byte(b);
        }
    }

    fn str(&mut self, s: &str) {
        (z ^ (z >> 31)) & test_support::mask()
    }
}

/// What tests use to prove that the hash only aligns: it can be cut to a few bits, so that unrelated children collide.
#[cfg(feature = "test-support")]
pub mod test_support {
    pub(super) fn mask() -> u64 {
        MASK.with(Cell::get)
    }
}

#[cfg(not(feature = "test-support"))]
mod test_support {
    pub(super) fn mask() -> u64 {
        u64::MAX
    }
}

// ----------------------------------------------------------------------------------------------------------- the canonical form
struct QName<'a> {
    ns: &'a str,
    local: &'a str,
}

impl QName<'_> {
    fn is(&self, n: &Name) -> bool {
        self.ns == n.ns && self.local == n.local
    }
}
impl Val<'_> {
    fn len(&self) -> usize {
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct CAttr<'a> {
    name: QName<'a>,
    val: Val<'a>,
    /// Counts as nothing when only the second document has it ([`Rules::ignored_when_extra`]): not in the hash that aligns the children.
    quiet: bool,
}
/// XML's white space.
fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n')
}

fn is_blank(s: &str) -> bool {
    s.chars().all(is_space)
}

// ----------------------------------------------------------------------------------------------------- the constraints of namespaces

/// Whether `name`, an element's or an attribute's that is no declaration, is no qualified name of XML Namespaces 1.0 (section 4): an empty prefix or local part, or a second
/// colon. The readers split such a name each its own way (`:x` is the default namespace's `x` to one, and `a:b:c` is `b:c` of `a`'s namespace).
fn not_a_qname(name: &str) -> bool {
    match name.split_once(':') {
        None => name.is_empty(),
        Some((prefix, local)) => prefix.is_empty() || local.is_empty() || local.contains(':'),
    }
}

/// Whether the attribute `key = value` breaks a constraint of XML Namespaces 1.0 (section 3): a declaration of a prefix to the empty URI (No Prefix Undeclaring), of `xml`
/// to another namespace than its own or of its namespace to another prefix or as the default, of `xmlns` or of its namespace (Reserved Prefixes and Namespace Names), a
/// declaration of an empty prefix or of one with a colon, and a name that is no qualified name ([`not_a_qname`]). `xml` declared as its own namespace is allowed.
///
/// Each of these is read otherwise by one reader of ours than by another (the drawing reader takes `xml` for its own namespace whatever is declared, and the sheet reader
/// binds it as declared; a prefix declared empty is no namespace to one and a foreign one to the other), so no reading of the check could be the same as both.
fn attribute_breaks(key: &str, value: &str) -> bool {
    if key == "xmlns" {
        return value == XML_NAMESPACE || value == XMLNS_NAMESPACE;
    }
    match key.strip_prefix("xmlns:") {
        Some(prefix) => {
            prefix.is_empty()
                || prefix.contains(':')
                || prefix == "xmlns"
                || value.is_empty()
                || value == XMLNS_NAMESPACE
                || (prefix == "xml") != (value == XML_NAMESPACE)
        }
        None => not_a_qname(key),
    }
}

/// Whether the name of an element breaks a constraint of XML Namespaces 1.0: it is no qualified name ([`not_a_qname`]), or its prefix is `xmlns` (section 3).
fn element_name_breaks(name: &str) -> bool {
    not_a_qname(name) || name.split_once(':').is_some_and(|(prefix, _)| prefix == "xmlns")
}

/// Whether the element `el` itself (its name and its attributes, not its children) breaks a constraint of XML Namespaces 1.0 ([`element_name_breaks`],
/// [`attribute_breaks`]).
fn element_breaks(el: &El) -> bool {
    element_name_breaks(&el.name) || el.attrs.iter().any(|(k, v)| attribute_breaks(k, v))
}

/// Whether an element of the tree of `root`, `root` included, breaks a constraint of XML Namespaces 1.0 ([`element_breaks`]). **A part that does is compared as bytes**, as a
/// part that does not parse is: its names are not ones the rules can read alike to every reader of ours. A walk on an explicit stack, counted: a step for each element
/// and each attribute. The walk that builds a part reads the same as it binds each element ([`Builder::bind`]); this one is for what that walk does not build (a child that counts
/// as nothing, and a part on one side only that may be no part).
fn breaks_namespaces(root: &El, work: &mut Work) -> bool {
    let mut stack = vec![root];
    let mut looked = 0usize;
    let mut broken = false;
    while let Some(el) = stack.pop() {
        looked = looked.saturating_add(1).saturating_add(el.attrs.len());
        if element_breaks(el) {
            broken = true;
            break;
        }
        stack.extend(el.children.iter().filter_map(|node| if let Node::El(child) = node { Some(child) } else { None }));
    }
    Work::add(&mut work.canon_steps, looked);
    broken
}

fn cmp_counted(a: &str, b: &str, work: &mut Work) -> Ordering {
    work.canon_bytes = work.canon_bytes.saturating_add(a.len().min(b.len()) as u64);
    a.cmp(b)
}

/// A paragraph's text as it is built (the white-space rules of ODF in the module documentation): one string, with the spaces of a run kept as a
/// count until a character or the end comes, so that the text costs what it is long, and not a piece for each word and each run.
struct Para {
    out: String,
    fn new(outermost: bool) -> Para {
    fn text(&mut self, t: &str) {
    fn explicit(&mut self, n: u128) {
    fn barrier(&mut self) -> Option<String> {
    fn finish(&mut self, outermost: bool) -> Option<String> {
struct Placing<'r> {
enum Mode {
struct Parent<'r, 'a> {
    name: QName<'a>,
    placing: Option<Placing<'r>>,
}

// ------------------------------------------------------------------------------------------------------------------- the comparison

#[derive(Default)]
struct Sink {
    shown: Vec<Difference>,
    count: u64,
    part: String,
}

impl Sink {
    fn add(&mut self, found: Found, path: impl FnOnce() -> String) {
    fn part_only(&mut self, found: Found, name: Option<&str>) {
/// A part's name as a difference shows it: no control character, and not long.
fn label(name: &str) -> String {
    name.chars().take(MAX_PART_IN_DIFFERENCE).map(|c| if c.is_control() { '?' } else { c }).collect()
}

/// The parts of one side by name (folded when asked), sorted, with each part's place in the list. Equal names stay in the order given.
fn sorted_names<'n>(entries: &[Entry<'n>], fold_case: bool, work: &mut Work) -> Vec<(Cow<'n, str>, usize)> {
    let mut names: Vec<(Cow<'n, str>, usize)> = entries
        .iter()
        .enumerate()
        .map(|(i, e)| (if fold_case { Cow::Owned(e.name.to_ascii_lowercase()) } else { Cow::Borrowed(e.name) }, i))
        .collect();
    let mut counted = (0u64, 0u64);
    names.sort_by(|x, y| {
        counted.0 += 1;
        counted.1 += x.0.len().min(y.0.len()) as u64;
        x.0.cmp(&y.0).then(x.1.cmp(&y.1))
    });
    work.canon_steps = work.canon_steps.saturating_add(counted.0);
    work.canon_bytes = work.canon_bytes.saturating_add(counted.1);
    names
}

/// A part on one side only: a difference, unless it is a part [`Rules::parts_absent_when_empty`] lets go.
fn one_side(entry: Option<&Entry<'_>>, found: Found, rules: &Rules, limits: &XmlLimits, work: &mut Work, sink: &mut Sink) {
    if entry.is_some_and(|e| holds_an_empty_root(e, rules, limits, work)) {
        return;
    }
    sink.part_only(found, entry.map(|e| e.name));
}

/// Whether a part is one [`Rules::parts_absent_when_empty`] names and holds nothing: its name is of a listed kind ([`EmptyPart::named`]), it is meant as XML,
/// at most [`MAX_EMPTY_PART_BYTES`], parses within the limits, its root is that kind's root (by the namespace its own declarations bind, the only ones in
/// scope at the root) and the root holds nothing. Anything else, a part of another name whatever its root, a limit or damage included, is a part.
fn holds_an_empty_root(entry: &Entry<'_>, rules: &Rules, limits: &XmlLimits, work: &mut Work) -> bool {
    // The kinds this part's name is of: none, and it is the part it is before anything is read.
    let kinds = || rules.parts_absent_when_empty.iter().filter(|kind| (kind.named)(entry.name));
    if kinds().next().is_none() || !entry.xml || entry.bytes.len() > MAX_EMPTY_PART_BYTES {
        return false;
    }
    let Ok(root) = xml::parse_with_options(entry.bytes, limits, options_of(entry, rules), work) else { return false };
    let mut builder = Builder::new(rules, work);
    builder.bind(&root);
    let name = builder.expand(&root.name, false);
    let Some(kind) = kinds().find(|kind| name.is(&kind.root)) else { return false };
    // The root with the children the kind lets go, each holding nothing, left out (an `office:settings` that holds no setting is a part with nothing in it).
    let mut rest = El { name: root.name.clone(), attrs: root.attrs.clone(), children: Vec::new() };
    if !kind.children.is_empty() {
        rest.children.reserve(root.children.len());
        for node in &root.children {
            if let Node::El(child) = node {
                let child_name = builder.expand_with(child, &child.name);
                if kind.children.iter().any(|n| child_name.is(n)) && builder.holds_nothing(child, child_name) {
                    continue;
                }
            }
            rest.children.push(node.clone());
        }
    }
    let empty = builder.holds_nothing(if kind.children.is_empty() { &root } else { &rest }, name);
    // A part that breaks a constraint of XML Namespaces 1.0 is bytes (see [`breaks_namespaces`]), and so a part, as one that does not parse is: asked last, and only of a part
    // that holds nothing (which is small), since any other is a part already.
    empty && !breaks_namespaces(&root, builder.work)
}

/// Whether `entry` is a part [`Rules::parts_absent_when_empty`] lets go: of a listed kind, meant as XML, small enough to read, its root that kind's and holding nothing but the
/// children the kind lets go, each holding nothing. A format whose manifest lists every part (ODF's) asks this to leave the part's row out too.
pub fn part_holds_nothing(entry: &Entry<'_>, rules: &Rules, limits: &XmlLimits, work: &mut Work) -> bool {
    holds_an_empty_root(entry, rules, limits, work)
}

/// Whether both sides' parts of one name are parts [`Rules::parts_absent_when_empty`] lets go: then each is the same as no part, and the two are the same (an
/// empty `settings.xml` is no `settings.xml`, whichever empty form it takes).
fn both_empty(a: &Entry<'_>, b: &Entry<'_>, rules: &Rules, limits: &XmlLimits, work: &mut Work) -> bool {
    !rules.parts_absent_when_empty.is_empty() && holds_an_empty_root(a, rules, limits, work) && holds_an_empty_root(b, rules, limits, work)
}

/// How a part is parsed: a part [`Rules::doctype_parts`] names may begin with a DOCTYPE that holds only an external id, which is read and is no content; any other part, and
/// any other DOCTYPE, is refused as ever.
fn options_of(entry: &Entry<'_>, rules: &Rules) -> ParseOptions {
    ParseOptions { allow_external_doctype: rules.doctype_parts.contains(&entry.name), ..ParseOptions::default() }
}

/// Whether the XML error is a limit (the part is too large to say anything of) and not damage (the part is bytes).
fn is_limit(e: &XmlError) -> bool {
    matches!(e, XmlError::TooDeep { .. } | XmlError::TooManyNodes { .. } | XmlError::AttributeTooLarge { .. })
}

fn compare_pair(a: &Entry<'_>, b: &Entry<'_>, rules: &Rules, limits: &XmlLimits, work: &mut Work, sink: &mut Sink) -> Result<(), Refusal> {
    sink.part = label(a.name);
    // The same bytes are the same content, under any rule.
    if a.bytes == b.bytes {
        Work::add(&mut work.canon_bytes, a.bytes.len());
        return Ok(());
    }
    if both_empty(a, b, rules, limits, work) {
        return Ok(());
    }
    if a.xml && b.xml {
        // A part the limits refuse is refused before its partner is read: nothing is built for a pair that cannot be compared.
        let ta = xml::parse_with_options(a.bytes, limits, options_of(a, rules), work);
        if let Err(e) = &ta
            && is_limit(e)
        {
            return Err(e.clone().into());
        }
        let tb = xml::parse_with_options(b.bytes, limits, options_of(b, rules), work);
        match (ta, tb) {
            (Ok(ta), Ok(tb)) => return compare_trees(&ta, &tb, rules, work, sink),
            (_, Err(e)) if is_limit(&e) => return Err(e.into()),
            _ => {}
        }
    }
    sink.add(Found::Bytes, String::new);
    Ok(())
}

fn compare_trees(a: &El, b: &El, rules: &Rules, work: &mut Work, sink: &mut Sink) -> Result<(), Refusal> {
    let ctx = Ctx { in_para: false };
    // The names that are free: the definitions of the two sides are matched by their content, before either tree is built.
    let (na, nb) = match names::resolve(rules, a, b, work)? {
        Some((na, nb)) => (Some(na), Some(nb)),
        None => (None, None),
    };
    let (ca, a_breaks) = {
        let mut builder = Builder::with_naming(rules, work, na);
        let built = builder.build(a, ctx, 0)?;
        (built, builder.breaks)
    };
    let (cb, b_breaks) = {
        let mut builder = Builder::with_naming(rules, work, nb);
        let built = builder.build(b, ctx, 0)?;
        (built, builder.breaks)
    };
    // A part that breaks a constraint of XML Namespaces 1.0 is not one the rules can read: it is its bytes, as a part that does not parse is, and the two are not the same bytes
    // (the caller compared those first). Both sides are built first, so that a refusal is the same whichever side is first.
    if a_breaks || b_breaks {
        sink.add(Found::Bytes, String::new);
        return Ok(());
    }
    let mut cmp = Cmp { sink, path: Vec::new(), work, rules };
    let root = PathSeg { local: ca.name.local, mark: Mark::Item, index: 0 };
    cmp.element(&ca, &cb, root);
    Ok(())
}
