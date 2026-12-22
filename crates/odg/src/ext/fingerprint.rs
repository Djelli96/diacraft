//! Tier 3, LibreOffice edits win: the fingerprints of the native outputs a tier-2 item determined (the `fp-` names; the normalisation list; the design's "Tier 3").
//!
//! **What a fingerprint is.** A tier-2 item (a text, a name, a link to a master, a `Geometry` section, a cell) rests on **native outputs**: the characters in
//! the `text:p`, the `draw:name`, the path in `draw:enhanced-geometry`, the style attribute a cell was written as. When the writer writes the item it writes beside
//! it the fingerprint of those outputs as it wrote them (`diacraft:fp-<item>` on the same `style:graphic-properties`, so that it survives a LibreOffice save as
//! the item does). When the reader meets the item it works out the fingerprint of the outputs the file has now and compares: **the item is
//! stale only when its outputs changed** (a path edited, a text retyped, a name changed, a line end set to another marker), and a stale item is dropped, so the
//! native reading stands. **A change of what the item took as input does not make it stale**: a move or a resize leaves the path as it was (LibreOffice stretches
//! the stored path to the new frame), so the `Geometry` section of a moved or resized shape is still its own.
//!
//! **What it is not.** A fingerprint says whether outputs changed. It is no integrity check and no secret: a file can hold any fingerprint it likes, which gives it
//! nothing it could not write as tier 2 directly.
//!
//! **The hash.** FNV-1a over 64 bits (offset basis `0xcbf29ce484222325`, prime `0x100000001b3`), written by hand so that the file's bytes mean the same in every
//! build of every version: `std`'s hashers promise no algorithm and a toolchain that changed one would make every file read as stale. Its text is 16 lowercase
//! hexadecimal digits, so "a fingerprint of the wrong length" has a meaning (it is no fingerprint). Every input is length-prefixed and starts with the name of what
//! is hashed, so that two things hash alike only when their canonical forms are the same bytes.
//!
//! **What an item without a fingerprint means.** Tier 2 that another program wrote has none: **no fingerprint is not judged**, and the item stands as it is. A fingerprint that is not 16 lowercase hexadecimal digits is read as none, with one warning.
//!
//! **Normalisation** (what a LibreOffice save rewrites with no edit, and so must not change a fingerprint): runs of white space in a path, a view box or a list of
//! modifiers are one space; a colour's letters are lower case; a number that is a whole number is its integer. A path is hashed as its text (no
//! attribute of the geometry is added, removed or changed by an unedited, moved, resized or restyled save). **Left out of every fingerprint**, since LibreOffice
//! recomputes them: a connector's route, a custom shape's text areas and glue points, the frame's size and place (inputs), a marker's width
//! (rounded to a thousandth of a centimetre), a length of any kind, `draw:text-style-name`, an empty paragraph, and a flip (`draw:mirror-horizontal` and
//! `-vertical` are the pose cells `FlipX` and `FlipY`: a flip turns the shape and leaves the path as it is, an input like the size).

use diacraft_doc::{Cell, FormulaSlot, SectionKey, Sheet};

use super::names;
const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0000_0100_0000_01b3;

pub(crate) struct Fp(u64);
/// FNV-1a over 64 bits, fed whole fields.
#[derive(Clone, Debug)]
pub(crate) struct Digest(u64);
    fn byte(&mut self, b: u8) {
/// The FNV-1a-64 of plain bytes: the published algorithm, with no field structure (what the vectors of the unit tests pin).
#[cfg(test)]
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut d = Digest(OFFSET);
    for b in bytes {
        d.byte(*b);
    }
    d.0
}
// ------------------------------------------------------------------------------------------------------------------ the formatting of a text

/// The cells of a `Character` row that the fingerprint of a text's formatting covers: what a run's style says as a value that stays what it is under a LibreOffice save (a flag, a colour, a
/// name, a size in points to a tenth). **Lengths a save rounds are left out** (`Letterspace`, a paragraph's indents and spacing).
pub(crate) const RUN_CELLS: [&str; 12] =
    ["Style", "Size", "Case", "DblUnderline", "Strikethru", "DoubleStrikethrough", "Overline", "Pos", "Color", "FontScale", "Font", "AsianFont"];

/// The cells of a `Paragraph` row that the fingerprint covers.
pub(crate) const PARAGRAPH_CELLS: [&str; 5] = ["HorzAlign", "Flags", "Bullet", "BulletStr", "BulletFont"];

/// The cells of a run's row whose 0 is what no cell says: the normal case, no double underline, no line through, no overline, the normal position.
const OFF_AT_ZERO: [&str; 6] = ["Case", "DblUnderline", "Strikethru", "DoubleStrikethrough", "Overline", "Pos"];

/// is made from beside the path it writes.
pub(crate) const NEW_VIEW_BOX: &str = "0 0 21600 21600";
pub(crate) const NEW_SHAPE_TYPE: &str = "non-primitive";

/// The `NameU` of the built-in master that is DiaCraft's filled diamond: a custom end whose `USE` names it is written as the diamond's own marker.
pub(crate) const FILLED_DIAMOND: &str = "Filled Diamond";

/// The cells whose native output is one style attribute with a value that stays what it is under a LibreOffice save: a number that is a whole number, or a
/// colour, so that no rounding LibreOffice does (lengths and widths to a thousandth of a centimetre) reaches them.
pub(crate) const CELLS: [&str; 11] = [
    "BeginArrow",
    "EndArrow",
    "BeginArrowSize",
    "EndArrowSize",
    "FillPattern",
    "FillGradientEnabled",
    "FillForegnd",
    "FillBkgnd",
    "LinePattern",
    "LineColor",
    "LineCap",
];

/// The cells the shadow attributes of a style stand for. They are judged apart from [`CELLS`]: by the shadow the markup says ([`shadow_fp`]) and not each by one attribute.
pub(crate) const SHADOW_CELLS: [&str; 6] =
    ["ShdwPattern", "ShapeShdwType", "ShdwForegnd", "ShdwForegndTrans", "ShapeShdwOffsetX", "ShapeShdwOffsetY"];

/// What an outline is made of in the file: the kind of element and the attributes and children that define the path, each as the file spells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OutlineKind {
    /// `draw:custom-shape`: its `draw:enhanced-geometry`.
    Custom,
    /// `draw:path`: `svg:d`.
    Path,
    /// `draw:polygon` and `draw:polyline`: `draw:points`.
    Points,
}

/// The fingerprint of an outline and of its parts: **the whole** is what a tier-2 item of the outline is judged by, and the parts let a save that rewrites one part of the
/// outline (the path of a custom shape: `draw:enhanced-path`) make the whole again from the new text and the fingerprints of the parts it left as the file has them,
/// without the file's other parts at hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OutlineFp {
    pub kind: OutlineKind,
    pub whole: Fp,
    /// The path (`draw:enhanced-path`, `svg:d`, `draw:points`).
    pub path: Fp,
    /// `draw:modifiers`.
    pub modifiers: Fp,
    /// The view box, the type, the equations and the handles.
    pub rest: Fp,
}

/// A stretch of characters and the formatting they have: the run's row and the paragraph's, as digests, `None` for none.
type Stretch = (Option<Fp>, Option<Fp>, u64);


// ------------------------------------------------------------------------------------------------------------------ the items

const TEXT: &str = "text";
const FORMAT: &str = "format";
const VSDX: &str = "vsdx";
const FOREIGN: &str = "foreign";
const NAME: &str = "name";
const MASTER: &str = "master";
const CELL: &str = "c-";

// ------------------------------------------------------------------------------------------------------------------ the outputs

/// Runs of white space are one space, and none leads or trails.
fn spaced(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for word in text.split_ascii_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

/// The fingerprint of a shape's text: its characters, one paragraph after another between U+000A, as the reader counts them. The markers
/// and the rows of a run's formatting are not part of it; an empty paragraph is no text.
pub(crate) fn text_fp(plain: &str) -> Fp {
    Digest::new("text").text(plain).finish()
}

/// The characters of a text as the fingerprint counts them: the characters and the shown text of each field, and no marker.
///
/// **A known limit**: the shown text of a field is part of the characters, so a field whose shown text another program refreshes on a save with
/// no edit (a date, a file name, a page number) changes them, and a carried text of a shape whose markup holds such a field is then told stale and left out. The
/// probe's rules do not cover it. The writer writes the shown text of a field as plain characters (no field element), so a file DiaCraft wrote is not in this
/// case; a file another program wrote, whose shape carries a text, may be.
pub(crate) fn plain_of(text: &diacraft_doc::Text) -> String {
    use diacraft_doc::TextPart;
    let mut out = String::new();
    for part in &text.parts {
        match part {
            TextPart::Chars(c) => out.push_str(c),
            TextPart::Fld { text, .. } => out.push_str(text),
            TextPart::Cp(_) | TextPart::Pp(_) | TextPart::Tp(_) | TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_) => {}
        }
    }
    out
}

/// What a cell says, as the fingerprint of a formatting takes it: the value (the writer writes the cached value of a formula, and the reader gives one), a whole number as its integer, a
/// font size in points to a tenth, any other number to four places, a text in lower case.
fn format_value(name: &str, cell: &Cell) -> String {
    match cell.value.as_ref() {
        None => "empty".to_owned(),
        Some(v) => match v.number() {
            Some(n) if name == "Size" && n.is_finite() => format!("pt {:.1}", n * 72.0),
            Some(n) if n.is_finite() && n.fract() == 0.0 && n.abs() < 1e15 => format!("integer {n:.0}"),
            Some(n) => format!("number {n:.4}"),
            None => format!("text {}", v.text().to_ascii_lowercase()),
        },
    }
}

/// Whether a cell says what no cell says, for the fingerprint of a formatting: **a mark that is off** ([`OFF_AT_ZERO`] at 0). Another program writes such a property or leaves it out as it sees fit,
/// and the reader makes a cell of what a style writes of its own: LibreOffice 26.8.2.2 added `fo:text-transform="none"` beside a `fo:font-variant` and left out a `style:text-underline-style="none"` that
/// its own default style says (measured by on a null save of an `.odg` DiaCraft wrote), which made the rows of a run that rode in DiaCraft's data stale though nothing was edited, so
/// DiaCraft's model changed in a shape the other program did not change (the 50 of 111 bold edits that changed more than one shape).
fn is_said_as_none(name: &str, cell: &Cell) -> bool {
    OFF_AT_ZERO.contains(&name) && cell.formula.text().is_none() && cell.value.as_ref().and_then(diacraft_doc::Value::number) == Some(0.0)
}

/// The digest of each row of the section `section` of `sheet` that has any of the cells `names`, by the row's `IX`: **one pass over the section's rows** (a text of a hundred thousand markers
/// is no search of the rows for each), each row looked at is a step. A row that says nothing this fingerprint covers is none (it is no formatting); the first row of an `IX` stands.
fn rows_format(sheet: &diacraft_doc::Sheet, section: &str, names: &[&str], steps: &mut u64) -> std::collections::HashMap<u32, Fp> {
    let mut out: std::collections::HashMap<u32, Fp> = std::collections::HashMap::new();
    let mut seen: std::collections::HashSet<u32> = std::collections::HashSet::new();
    for found in sheet.sections.iter().filter(|s| s.name.as_str() == section) {
        for row in found.rows.iter() {
            *steps = steps.saturating_add(1);
            let Some(ix) = row.ix else { continue };
            if !seen.insert(ix) {
                continue;
            }
            let mut d = Digest::new("format-row");
            let mut any = false;
            for name in names {
                if let Some(cell) = row.cells.get(*name).filter(|cell| !is_said_as_none(name, cell)) {
                    d.text(name).text(&format_value(name, cell));
                    any = true;
                }
            }
            if any {
                out.insert(ix, d.finish());
            }
        }
    }
    out
}

/// The fingerprint of a text's formatting: the characters in stretches that have one formatting each (a run's row and a paragraph's, **by what their cells say and not by their `IX`**, which
/// a reader numbers anew), the stretches that follow each other with one formatting made one, and **a marker whose row says nothing the same as none**. A text with no marker and a text whose markers
/// name rows with no cell that this fingerprint covers have the same one, which is the plain text's ([`plain_format_fp`]). `sheet` is the sheet that holds the rows (a read's, before the item
/// is put over it).
pub(crate) fn format_fp(text: &diacraft_doc::Text, sheet: &diacraft_doc::Sheet, steps: &mut u64) -> Fp {
    use diacraft_doc::TextPart;
    let mut stretches: Vec<Stretch> = Vec::new();
    let (mut run, mut para): (Option<Fp>, Option<Fp>) = (None, None);
    // The rows are looked at once each, and only when the text has a marker that names one.
    let has = |f: fn(&TextPart) -> bool| text.parts.iter().any(f);
    let runs = if has(|p| matches!(p, TextPart::Cp(_))) { rows_format(sheet, "Character", &RUN_CELLS, steps) } else { Default::default() };
    let paras = if has(|p| matches!(p, TextPart::Pp(_))) { rows_format(sheet, "Paragraph", &PARAGRAPH_CELLS, steps) } else { Default::default() };
    for part in &text.parts {
        *steps = steps.saturating_add(1);
        let count = match part {
            TextPart::Chars(c) => c.chars().count(),
            TextPart::Fld { text, .. } => text.chars().count(),
            TextPart::Cp(ix) => {
                run = runs.get(ix).copied();
                0
            }
            TextPart::Pp(ix) => {
                para = paras.get(ix).copied();
                0
            }
            TextPart::Tp(_) | TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_) => 0,
        };
        if count == 0 {
            continue;
        }
        let count = u64::try_from(count).unwrap_or(u64::MAX);
        match stretches.last_mut() {
            Some(last) if last.0 == run && last.1 == para => last.2 = last.2.saturating_add(count),
            _ => stretches.push((run, para, count)),
        }
    }
    stretches_fp(&stretches)
}

/// The fingerprint of the formatting of a text of `characters` characters that has none: what a save writes of a text it writes as plain characters, and what a reader makes of it.
pub(crate) fn plain_format_fp(characters: u64) -> Fp {
    stretches_fp(&if characters == 0 { Vec::new() } else { vec![(None, None, characters)] })
}

fn stretches_fp(stretches: &[Stretch]) -> Fp {
    let mut d = Digest::new("text-format");
    for (run, para, count) in stretches {
        let one = |fp: &Option<Fp>| fp.map_or([0u8; 8], |f| f.0.to_le_bytes());
        d.text(if run.is_some() { "run" } else { "-" }).field(&one(run));
        d.text(if para.is_some() { "para" } else { "-" }).field(&one(para));
        d.field(&count.to_le_bytes());
    }
    d.finish()
}

/// The fingerprint of the native outputs a shape's VSDX data sits beside: its `draw:name`'s and its outline's (none for an element that has none: a line, a connector, a picture frame).
pub(crate) fn vsdx_fp(name: Fp, outline: Option<Fp>) -> Fp {
    let mut d = Digest::new("vsdx");
    d.field(&name.0.to_le_bytes());
    match outline {
        Some(o) => d.text("outline").field(&o.0.to_le_bytes()),
        None => d.text("none"),
    };
    d.finish()
}

/// The fingerprint of the picture a shape's foreign data sits beside: its length and its first eight bytes (what tells one picture from another without reading it again), or none.
pub(crate) fn picture_fp(bytes: Option<&[u8]>) -> Fp {
    let mut d = Digest::new("picture");
    match bytes {
        Some(b) => d.text("some").field(&u64::try_from(b.len()).unwrap_or(u64::MAX).to_le_bytes()).field(b.get(..8).unwrap_or(b)),
        None => d.text("none"),
    };
    d.finish()
}

/// The fingerprint of a shape's names: its `draw:name`, which the reader gives both `Name` and `NameU`, or none.
pub(crate) fn name_fp(draw_name: Option<&str>) -> Fp {
    let mut d = Digest::new("name");
    match draw_name {
        Some(name) => d.text("some").text(name),
        None => d.text("none"),
    };
    d.finish()
}

fn kind_name(kind: OutlineKind) -> &'static str {
    match kind {
        OutlineKind::Custom => "custom",
        OutlineKind::Path => "path",
        OutlineKind::Points => "points",
    }
}

/// The fingerprint of a text part of an outline (the path, the modifiers): white space runs are one space, none is `-`.
fn part_fp(label: &str, value: Option<&str>) -> Fp {
    let mut d = Digest::new(label);
    match value {
        Some(v) => d.text(&spaced(v)),
        None => d.text("-"),
    };
    d.finish()
}

/// The fingerprint of the path of an outline (`draw:enhanced-path`, `svg:d` or `draw:points`) as the text `path`.
pub(crate) fn path_part(path: &str) -> Fp {
    part_fp("outline-path", Some(path))
}

/// The whole outline from its parts.
pub(crate) fn join_outline(kind: OutlineKind, path: Fp, modifiers: Fp, rest: Fp) -> Fp {
    let mut d = Digest::new("outline");
    d.text(kind_name(kind)).field(&path.0.to_le_bytes()).field(&modifiers.0.to_le_bytes()).field(&rest.0.to_le_bytes());
    d.finish()
}

/// The fingerprints of a shape's outline, whole and by part. Equations are in order; handles are by the sorted names and values of their attributes, so that
/// LibreOffice writing a handle's attributes in another order is no edit.
pub(crate) fn outline_parts(o: &Outline<'_>) -> OutlineFp {
    let path = part_fp("outline-path", o.path);
    let modifiers = part_fp("outline-modifiers", o.modifiers);
    let mut rest = Digest::new("outline-rest");
    for (label, value) in [("view-box", o.view_box), ("type", o.shape_type)] {
        rest.text(label);
        match value {
            Some(v) => rest.text(&spaced(v)),
            None => rest.text("-"),
        };
    }
    rest.text("equations");
    for (name, formula) in &o.equations {
        rest.text(name).text(&spaced(formula));
    }
    rest.text("handles");
    for handle in &o.handles {
        let mut sorted: Vec<(&str, String)> = handle.iter().map(|(n, v)| (*n, spaced(v))).collect();
        sorted.sort();
        rest.text("handle");
        for (n, v) in &sorted {
            rest.text(n).text(v);
        }
    }
    let rest = rest.finish();
    OutlineFp { kind: o.kind, whole: join_outline(o.kind, path, modifiers, rest), path, modifiers, rest }
}

/// The fingerprint of a shape's outline (the whole of [`outline_parts`]).
pub(crate) fn outline_fp(o: &Outline<'_>) -> Fp {
    outline_parts(o).whole
}

/// The view box a new custom shape's geometry element is written with (`write/shapes.rs`), and its `draw:type`: what the fingerprint of the outline of a new shape
/// The fingerprint of the outline of a new custom shape whose `draw:enhanced-path` is `path`: the geometry element the writer makes has that path, the view box
/// [`NEW_VIEW_BOX`] and the type [`NEW_SHAPE_TYPE`], and no equation, modifier, mirror or handle.
pub(crate) fn new_custom_outline_fp(path: &str) -> Fp {
    let mut o = Outline::new(OutlineKind::Custom);
    o.path = Some(path);
    o.view_box = Some(NEW_VIEW_BOX);
    o.shape_type = Some(NEW_SHAPE_TYPE);
    outline_fp(&o)
}

/// Whether the cell `name` says the custom line end 254: a drawing draws number 4's marker for it, and the cell itself is tier 2.
pub(crate) fn is_custom_end(name: &str, cell: &Cell) -> bool {
    matches!(name, "BeginArrow" | "EndArrow") && cell.value.as_ref().and_then(diacraft_doc::Value::number) == Some(254.0)
}

/// Whether the cell `name` is a `LinePattern` that says 254, a master as the line's pattern: the writer writes a solid stroke for it, which the reader rebuilds as 1, and the cell
/// itself is tier 2.
pub(crate) fn is_custom_line_pattern(name: &str, cell: &Cell) -> bool {
    name == "LinePattern" && cell.value.as_ref().and_then(diacraft_doc::Value::number) == Some(254.0)
}

/// Whether the cell `name` is a custom line end (254) whose formula is `USE("Filled Diamond")`, DiaCraft's own filled diamond: the writer draws a marker of its form for it and not number
/// 4's. The name is the master's `NameU`, as `calc` finds a master by it; another master of that name is drawn as the diamond in another program, and the cells
/// that the file carries say the true one in DiaCraft.
pub(crate) fn is_filled_diamond(name: &str, cell: &Cell) -> bool {
    use diacraft_formula::Expr;
    if !is_custom_end(name, cell) {
        return false;
    }
    let FormulaSlot::Local(formula) = &cell.formula else { return false };
    match formula.ast.as_ref() {
        Ok(Expr::Call(call)) if call.is("USE") => matches!(call.args.first(), Some(Some(Expr::Str(used))) if &**used == FILLED_DIAMOND),
        _ => false,
    }
}

/// Whether a cell's native output is fingerprinted.
pub(crate) fn is_fingerprinted_cell(name: &str) -> bool {
    CELLS.contains(&name)
}

/// The fingerprint of the cell `name` as the file's markup gives it (what the reader rebuilds), or of its absence. A formula is its text; a number that is a whole
/// number is its integer and any other a rounded decimal; a text is lower case (a colour's letters).
pub(crate) fn cell_fp(name: &str, native: Option<&Cell>) -> Fp {
    // `FillGradientEnabled` of the constant 0 is the cell's default, which the reader gives a solid fill and the writer does not carry (`native::tier2_with`): it says the same
    // as no cell at all, so that a frame whose style gives the 0 and a writer that expects none agree.
    let native = native.filter(|c| {
        !(name == "FillGradientEnabled"
            && matches!(c.formula, FormulaSlot::Absent)
            && c.value.as_ref().and_then(diacraft_doc::Value::number) == Some(0.0))
    });
    let mut d = Digest::new("cell");
    d.text(name);
    match native {
        None => d.text("absent"),
        Some(c) => match (&c.formula, &c.value) {
            (FormulaSlot::Local(_), _) => d.text("formula").text(c.formula.text().unwrap_or_default()),
            (_, Some(v)) => match v.number() {
                Some(n) if n.is_finite() && n.fract() == 0.0 && n.abs() < 1e15 => d.text("integer").text(&format!("{n:.0}")),
                Some(n) => d.text("number").text(&format!("{n:.6}")),
                None => d.text("text").text(&v.text().to_ascii_lowercase()),
            },
            (_, None) => d.text("empty"),
        },
    };
    d.finish()
}

/// Whether an item for the cell `name` is judged by the shadow attributes.
pub(crate) fn is_shadow_cell(name: &str) -> bool {
    SHADOW_CELLS.contains(&name)
}

/// The fingerprint of the shadow cell `name` as the file's shadow markup gives it (`markup`: what the reader makes of the style's attributes). What an item rests on: the pattern on whether the
/// shadow is shown; the type on that and, while it is shown, on where; each offset on both, which are one place; the colour and the transparency on their own attribute. A shadow that is not
/// said is a hidden one. **Normalised** as another program rewrites with no edit: a colour's letters are lower case, a transparency is a whole percent, and a length is on LibreOffice's grid of
/// 0.01 mm, whatever its unit.
pub(crate) fn shadow_fp(name: &str, markup: &Sheet) -> Fp {
    let value = |name: &str| markup.cells.get(name).and_then(|c| c.value.as_ref());
    // A number on a grid of `per` steps to one, 0 for none. The noise of a unit's conversion is taken off first, so that a length at the middle of a step (0.125 in is 317.5 hundredths of
    // a millimetre) goes one way from every unit; `+ 0.0` makes a negative zero a zero.
    let on_grid = |name: &str, per: f64| {
        let steps = value(name).and_then(diacraft_doc::Value::number).unwrap_or(0.0) * per;
        format!("{:.0}", ((steps * 1e6).round() / 1e6).round() + 0.0)
    };
    let shown = value("ShdwPattern").and_then(diacraft_doc::Value::number).is_some_and(|n| n != 0.0);
    let place = || format!("{} {}", on_grid("ShapeShdwOffsetX", 2540.0), on_grid("ShapeShdwOffsetY", 2540.0));
    let said = match name {
        "ShdwPattern" => if shown { "on" } else { "off" }.to_owned(),
        "ShapeShdwType" if shown => format!("on {}", place()),
        "ShapeShdwType" => "off".to_owned(),
        "ShapeShdwOffsetX" | "ShapeShdwOffsetY" => place(),
        "ShdwForegnd" => value("ShdwForegnd").map(|v| v.text().to_ascii_lowercase()).unwrap_or_default(),
        "ShdwForegndTrans" => on_grid("ShdwForegndTrans", 100.0),
        _ => String::new(),
    };
    Digest::new("shadow").text(name).text(&said).finish()
}

/// The fingerprint of a line end whose marker is not one of DiaCraft's own (`Marker::Other`: another program's marker, which the reader gives the stand-in 4):
/// not the fingerprint of the cell 4, which is DiaCraft's own number 4's.
pub(crate) fn other_marker_fp(name: &str) -> Fp {
    Digest::new("cell").text(name).text("other marker").finish()
}

#[cfg(test)]
mod tests {
    fn custom<'a>(path: &'a str) -> Outline<'a> {
    fn cell(value: Value) -> Cell {
        assert_eq!(
            cell_fp("FillForegnd", Some(&cell(Value::from_text("#FF0000")))),
            cell_fp("FillForegnd", Some(&cell(Value::from_text("#ff0000"))))
        );
        assert_ne!(
            cell_fp("FillForegnd", Some(&cell(Value::from_text("#ff0000")))),
            cell_fp("FillForegnd", Some(&cell(Value::from_text("#ff0001"))))
        );
}
