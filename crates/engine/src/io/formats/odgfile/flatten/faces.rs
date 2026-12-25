//! The faces of the texts that name none themselves, for the `.odg` writer (`diacraft_odg::WriteOptions::text_faces`): what the master of a shape, its styles, the root or the theme gives, as the
//! renderer reads it ([`diacraft_render::with_face_reader`]). The copy the writer is given has no link to a style sheet, and the writer runs no `THEMEVAL`.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Lookup, Owner, Reading, RowKey, Shape, ShapeRef, TextPart};

use super::{MAX_SHAPE_DEPTH, Work};

/// The face of each shape of `doc` whose words are on a row that names none, by the `ID` of the page and of the shape. A shape whose text names no face at all has no entry. Each shape visited is a
/// step, and each face asked for.
pub(super) fn text_faces(doc: &Document, work: &mut Work) -> Result<diacraft_odg::TextFaces, String> {
    // One string for each face, however many texts are drawn in it.
    let mut known: BTreeSet<Arc<str>> = BTreeSet::new();
    let mut out: HashMap<(u32, u32), Arc<str>> = HashMap::new();
    diacraft_render::with_face_reader(doc, |faces| {
        for page in &doc.pages {
            let mut stack: Vec<(ShapeRef, &Arc<Shape>)> = Vec::new();
            for (pos, shape) in page.shapes.iter().enumerate() {
                stack.push((ShapeRef::top(Owner::Page(page.id), u32::try_from(pos).map_err(|_| "a page has too many shapes".to_owned())?), shape));
            }
            while let Some((at, shape)) = stack.pop() {
                work.tick(1)?;
                if at.path.len() > MAX_SHAPE_DEPTH || shape.del {
                    continue;
                }
                for (place, member) in shape.children.iter().enumerate() {
                    stack.push((at.child(u32::try_from(place).map_err(|_| "a group has too many members".to_owned())?), member));
                }
                let Some(run) = unnamed_run(shape) else { continue };
                work.tick(1)?;
                // (A number is a place in a table of faces, and no name.)
                let Some(family) = faces.named_font(&at, run).filter(|family| family.parse::<f64>().is_err()) else { continue };
                let family = known.get(family.as_str()).cloned().unwrap_or_else(|| Arc::from(family));
                known.insert(Arc::clone(&family));
                out.try_reserve(1).map_err(|_| "there is not enough memory to save the faces of the texts".to_owned())?;
                out.insert((page.id, shape.id), family);
            }
        }
        Ok(Arc::new(out))
    })
}

/// The first run of the words of `shape` whose own row names no face: 0 for a shape that shows the words of its master, `None` for one with no words and for one whose rows all name a face.
fn unnamed_run(shape: &Shape) -> Option<u32> {
    let Some(text) = &shape.text else { return (shape.master.is_some() || shape.master_shape.is_some()).then_some(0) };
    let mut row = 0;
    for part in &text.parts {
        let shown = match part {
            TextPart::Cp(ix) => {
                row = *ix;
                false
            }
            TextPart::Chars(chars) => !chars.is_empty(),
            TextPart::Fld { text, .. } => !text.is_empty(),
            _ => false,
        };
        if shown && !names_a_face(shape, row) {
            return Some(row);
        }
    }
    None
}

/// Whether the row `ix` of `Character` of `shape` itself names a face: `Themed` stands for the theme's, and 0 for none.
fn names_a_face(shape: &Shape, ix: u32) -> bool {
    match shape.sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(ix), "Font")) {
        Lookup::Found(cell) => {
            cell.value.as_ref().is_some_and(|font| !matches!(font.reading(), Reading::Empty | Reading::Themed) && font.number() != Some(0.0))
        }
        _ => false,
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/flatten/faces/tests.rs"]
mod tests;
