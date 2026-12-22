//! A shape's text as the paragraphs and runs the file will hold (retext):
//! each paragraph of the model with the `Paragraph` row its `pp` markers give it and the `Character` row of
//! each of its runs, the rows turned into the attributes of an automatic style, and the plan that sets the paragraphs of the file beside those of the model.
//!
//! * **Which row holds where**: a `cp` holds until the next `cp`, across paragraphs; a text with no marker has row 0; the last `pp` before
//!   a paragraph's end sets the whole paragraph, and holds until the next. A run is a stretch of one paragraph under one `Character` row; a row no cell of which
//!   the writer writes is a run with no style at all. **Two models are compared by the cells of their rows, never by the `IX`** (the engine numbers the rows of
//!   a text anew when it formats part of one), so a paragraph is the same when its characters, the cells of its `Paragraph` row and the cells of the row of each
//!   run are.
//! * **A row's attributes** (inverted): the cells a row holds become `style:text-properties` (a run's) or `style:paragraph-properties` (a paragraph's)
//!   attributes, and a cell this does not map is refused in words. A face is named by the `style:font-face` of the file that declares it (the part's
//!   declarations are looked at when the style is written, and a face none declares is declared there, R22: the number 0 is the document's own face and names
//!   none). The cells of a bullet belong to the list, not the paragraph: a paragraph whose row has them is the item of a `text:list` with an automatic list style
//!   made from them ([`ListSpec`]), beside a neighbour that has the same row it is an item of that neighbour's list.
//! * **The plan** ([`plan`]): the paragraphs of the file and of the model are set beside each other in linear time: the paragraphs that are alike at the head and
//!   at the tail are kept; the rest, when the counts are the same, pair by place; when they are not, each paragraph of the model that is like a paragraph of the file
//!   after the one matched before it is kept, and the others pair by place within the gaps, the extra ones of the model inserted and the extra ones of the file taken
//!   out. Whatever is kept keeps its bytes.
use super::lengths::length_text;
use super::stylemap::{CellVal, Op, Val, is_colour};
use crate::lang::{self, Letters};
use crate::read::names::Ns;
use crate::read::units::LenUnit;
    pub fields: Vec<super::zero::FieldAt>,
}

/// Room for as many paragraphs as a test makes.
#[cfg(test)]
#[cfg(test)]
pub(crate) fn no_palette(_: i64) -> Option<String> {
    None
}

    let mut parts: Vec<Part> = Vec::new();
    let mut bullet = false;
    if cells.is_empty() {
        return Ok(None);
    }
    let get = |n: &str| cells.iter().find(|(name, _)| *name == n).map(|(_, v)| v);
    let number = |n: &str| -> Result<Option<f64>, &'static str> {
        match get(n) {
    };
    // What a cell is, for the groups that stand on one cell: its value and unit.
    let sig_of = |v: &CellVal| format!("{}|{}", v.text, v.unit.as_deref().unwrap_or(""));
    let part = |id: &'static str, sig: String, ops: Vec<Op>| Part { id, sig, ops, faces: Vec::new() };
    if paragraph {
        let is_bullet = number("Bullet")?.is_some_and(|b| b != 0.0);
        bullet = is_bullet;
        let list = if is_bullet { Some(list_spec(&cells)?) } else { None };
        for (name, v) in &cells {
                    let rtl = get("Flags").and_then(|f| f.number) == Some(1.0);
                    parts.push(part("HorzAlign", format!("{}#{}", sig_of(v), get("Flags").map(sig_of).unwrap_or_default()), ops));
                "IndLeft" | "IndFirst" if is_bullet => {
                    parts.push(part(if *name == "IndLeft" { "IndLeft" } else { "IndFirst" }, sig_of(v), Vec::new()))
                }
        return Ok(Some(finish(key, parts, bullet, list)));
    }
    for (name, v) in &cells {
        let n = v.number;
        match *name {
            "Size" => {
                let inches = n.filter(|x| x.is_finite() && *x >= 0.0).ok_or(WORDS_VALUE)?;
                parts.push(part(
                    "Size",
                    sig_of(v),
                    vec![text(2, Ns::Fo, "font-size", &length_text(written_size(inches), LenUnit::Pt).ok_or(WORDS_VALUE)?)],
                ));
            }
            "Style" => {
                let bits = n.filter(|x| x.is_finite() && x.fract() == 0.0 && *x >= 0.0 && *x <= 63.0).ok_or(WORDS_VALUE)? as u32;
                parts.push(part("Style", format!("{}|{}", bits & !4, v.unit.as_deref().unwrap_or("")), ops));
            }
            }
            "Case" => {
                let word = match n {
                parts.push(part("Case", sig_of(v), vec![text(2, Ns::Fo, "text-transform", word)]));
            }
            "Pos" => {
                let word = match n {
                parts.push(part("Pos", sig_of(v), vec![text(2, Ns::Style, "text-position", word)]));
            }
            "Color" => {
                let named = || n.filter(|x| x.fract() == 0.0 && x.abs() < 1e9).and_then(|x| palette(x as i64));
                parts.push(part("Color", sig_of(v), vec![text(2, Ns::Fo, "color", &hex.to_ascii_lowercase())]));
            }
            "Letterspace" => {
                let inches = n.filter(|x| x.is_finite()).ok_or(WORDS_VALUE)?;
                let write =
                    if inches == 0.0 { text(2, Ns::Fo, "letter-spacing", "normal") } else { op(2, Ns::Fo, "letter-spacing", Val::Length(inches)) };
                parts.push(part("Letterspace", sig_of(v), vec![write]));
            }
            "FontScale" => {
                let share = n.filter(|x| x.is_finite() && *x > 0.0).ok_or(WORDS_VALUE)?;
                parts.push(part(
                    "FontScale",
                    sig_of(v),
                    vec![text(2, Ns::Style, "text-scale", &format!("{}%", (share * 100.0 * 1e9).round() / 1e9))],
                ));
            }
            "Font" | "AsianFont" | "ComplexScriptFont" => {
                let (id, local) = match *name {
                match n {
                parts.push(group);
            }
            "LangID" => {
                if let Some(slot) = script {
                    let ops = lang::pairs(&said, slot).into_iter().map(|(ns, local, value)| text(2, ns, local, &value)).collect();
                    parts.push(part(lang::group_id(slot), sig_of(v), ops));
                    // The same cells are another style for a run of another script type: they are said in another triplet.
                    key.push_str(&format!("@{};", slot_number(slot)));
                }
            }
            "ComplexScriptSize" if n == Some(-1.0) => {}
            _ => return Err(WORDS_RUN_CELL),
        }
    }
    // The underline, the strike-through and the overline are each written from their cells together: single, double, or none.
    let flag = |n: &str| number(n).ok().flatten().map(|x| x != 0.0);
    let style_bits = number("Style").ok().flatten().map(|x| x as u32);
    let sig2 = |a: &str, b: &str| format!("{}#{}", get(a).map(sig_of).unwrap_or_default(), get(b).map(sig_of).unwrap_or_default());
        parts.push(part("Underline", format!("{bit}#{}", get("DblUnderline").map(sig_of).unwrap_or_default()), ops));
            get("Overline").map(sig_of).unwrap_or_default(),
    Ok(Some(finish(key, parts, bullet, None)))
    let mut out: Vec<View> = Vec::new();
    let Some(text) = text else {
        out.push(View::default());
        return Ok(out);
    };
    // The size is told before any of it is copied.
    if bytes > super::text::MOST_EDITED_TEXT {
                if super::splice::has_bad_char(c) {
                    return Err(super::splice::WORDS_XML_CHAR);
                }
                if c.contains('\r') {
                    return Err(super::splice::WORDS_CARRIAGE_RETURN);
                }
    // The row in force before the first marker is row 0.
    let mut pp = 0u32;
    // The paragraph being built: its characters, its runs so far and where the run in force began.
    let mut current = View::default();
    let mut at = 0usize;
    let mut run_start = 0usize;
    let mut run_row = 0u32;
    let mut letters = Letters::default();
    let (rows_c, rows_p) = (characters, paragraphs);
    // `close` ends the run in force at `at` and the paragraph with it when `last`.
    let mut closed: Vec<(usize, usize, u32, Letters)> = Vec::new();
    let finish = |current: &mut View,
                  closed: &mut Vec<(usize, usize, u32, Letters)>,
                  rows_c: &mut Rows<'_>,
                  rows_p: &mut Rows<'_>,
                  (pp, run_row): (u32, u32),
                  out: &mut Vec<View>,
                  steps: &mut u64|
     -> Result<(), &'static str> {
        if out.len() >= MOST_PARAGRAPHS {
            return Err(WORDS_PARAGRAPHS);
        }
        *steps = steps.saturating_add(closed.len() as u64 + 1);
        let mut view = std::mem::take(current);
        view.pp = rows_p.props(pp)?;
        if view.chars.is_empty() {
            view.empty = rows_c.props(run_row)?;
        }
        let mut runs: Vec<Run> = Vec::new();
        for (start, end, row, letters) in closed.drain(..) {
            let props = rows_c.props_in(row, letters.slot())?;
        out.try_reserve(1).map_err(|_| "there is not the memory for the paragraphs of a retext")?;
        out.push(view);
        Ok(())
    };
    for part in &text.parts {
            current.fields.try_reserve(1).map_err(|_| "there is not the memory for the paragraphs of a retext")?;
            let len = shown.chars().count();
            let from = current.chars.len();
            current.fields.push(super::zero::FieldAt { at, len, bytes: (from, from.saturating_add(shown.len())) });
                        if at > run_start {
                            closed.push((run_start, at, run_row, letters));
                        }
                        finish(&mut current, &mut closed, rows_c, rows_p, (pp, run_row), &mut out, steps)?;
                        at = 0;
                        run_start = 0;
                        letters = Letters::default();
                    }
                    current.chars.push_str(piece);
                    at += piece.chars().count();
                    if own_letters {
                        letters.add(piece);
                    }
                }
            }
            TextPart::Cp(ix) => {
                if at > run_start {
                    closed.push((run_start, at, run_row, letters));
                }
                run_start = at;
                run_row = *ix;
                letters = Letters::default();
            }
            TextPart::Pp(ix) => pp = *ix,
            _ => {}
        }
    }
    if at > run_start {
        closed.push((run_start, at, run_row, letters));
    }
    finish(&mut current, &mut closed, rows_c, rows_p, (pp, run_row), &mut out, steps)?;
    Ok(out)
}

/// The plan that makes the paragraphs `old` the paragraphs `new` (see the module documentation), `steps` counting what it walks: each paragraph of each list
/// once, and each look in the list of the file's paragraphs by their characters.
    // The paragraphs alike at the head and at the tail are kept.
    let (old_mid, new_mid) = (head..old.len() - tail, head..new.len() - tail);
    // In the middle, each paragraph of the model that is like a later paragraph of the file than the one matched before it is kept: by the characters first (the
    // file's paragraphs by a hash of their characters and then their place, so that the places of one text are together and in order), and the whole of a paragraph after.
    let mut places: Vec<(u64, usize)> = old_mid.clone().map(|k| (hasher.hash_one(old[k].chars.as_str()), k)).collect();
    places.sort_unstable();
    // A bucket for about each place (at most 2^22): the top bits of the hash, and where in the sorted list the places of each bucket start.
    let bits = bucket_bits(places.len());
    let bucket_of = |hash: u64| usize::try_from(hash >> (u64::BITS - bits)).unwrap_or(0);
    let mut starts: Vec<usize> = vec![0; (1usize << bits) + 1];
    for (hash, _) in &places {
        if let Some(count) = starts.get_mut(bucket_of(*hash) + 1) {
    // The place matched last, which is the floor: a later match is no earlier than it, and it is not matched twice.
        let bucket = bucket_of(hash);
    // The gaps between two matches pair by place; what is left over is inserted or taken out.
    fn flush(out: &mut Vec<Step>, old_from: usize, until_old: usize, new_from: usize, new_to: usize) {
            flush(&mut out, next_old, k, gap_from, j);
    flush(&mut out, next_old, old_mid.end, gap_from, new_mid.end);
mod held_paragraphs;
pub(crate) mod model;
#[cfg(test)]
mod plan_agrees;
#[cfg(test)]
mod row_key_agrees;
#[cfg(test)]
mod text_stamp_agrees;

#[cfg(test)]
mod tests {
    use super::*;

    fn view(chars: &str) -> View {
    use diacraft_doc::{Cell, CellName, Section, Value};

    fn number(x: f64) -> Cell {
        Cell::constant(Value::from_number(x).unwrap())
    }

    fn words(s: &str) -> Cell {
        Cell::constant(Value::from_text(s))
    }

    fn row(cells: &[(&str, Cell)]) -> Row {
    fn palette(index: i64) -> Option<String> {
    fn shown(props: &Props) -> Vec<String> {
    fn one(paragraph: bool, name: &str, cell: Cell) -> Result<Vec<String>, &'static str> {
        made(paragraph, &[(name, cell)])
    }
    #[test]
        let faces =
            row_props(&row(&[("Font", words("Arial")), ("AsianFont", words("SimSun")), ("ComplexScriptFont", words("Tahoma"))]), false, &palette)
        // What the palette hands over is held to the schema's form: no hash, a short or a long colour, and a name are no colour (the re-review fix
        // round 1, parked 8: `Rgba::hex` gives six digits and no hash, and the writer wrote them as they came).
    fn sheet(character: &[(u32, &[(&str, f64)])], paragraph: &[(u32, &[(&str, f64)])]) -> Sheet {
    fn viewed(sheet: &Sheet, parts: Vec<TextPart>) -> (Result<Vec<View>, &'static str>, u64) {
    fn plain(s: &str) -> TextPart {
        TextPart::Chars(Arc::from(s))
    }

    #[test]
        let props = row_props(&row(&[("Font", number(0.0)), ("AsianFont", number(0.0)), ("ComplexScriptFont", number(0.0))]), false, &palette)
            .unwrap()
            .unwrap();
        let with = |name: &str, v: Cell| -> Vec<(&str, Cell)> {
            base.iter().map(|(n, c)| if *n == name { (*n, v.clone()) } else { (*n, c.clone()) }).collect()
        };
            [
                "2Style.text-underline-style=solid",
                "2Style.text-underline-type=double",
                "2Style.text-underline-color=-",
                "2Style.text-underline-width=-"
            ]
            assert!(super::super::own::owns(&format!("{prefix}:{local}")).is_some(), "{prefix}:{local} is not on the ownership table");
        let props =
            row_props(&row(&[("Bullet", number(1.0)), ("IndLeft", number(0.5)), ("IndFirst", number(-0.25))]), true, &palette).unwrap().unwrap();
}
