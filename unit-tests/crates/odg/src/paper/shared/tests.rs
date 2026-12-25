use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Page, Value};

use super::*;

/// A drawing with a page for each pair of cells, one with neither for `None`.
fn drawing(pages: &[Option<(f64, f64)>]) -> Document {
    let mut doc = Document::new_blank();
    let blank = doc.pages.get(0).unwrap().clone();
    for (at, cells) in pages.iter().enumerate() {
        let mut page = Page { id: u32::try_from(at).unwrap(), ..(*blank).clone() };
        let sheet = Arc::make_mut(&mut page.sheet);
        for (name, value) in [("PageScale", cells.map(|c| c.0)), ("DrawingScale", cells.map(|c| c.1))] {
            sheet.cells.remove(name);
            if let Some(value) = value {
                sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(value).unwrap()));
            }
        }
        if at == 0 { *doc.pages.get_mut(0).map(Arc::make_mut).unwrap() = page } else { doc.pages.push(Arc::new(page)) }
    }
    doc
}

#[test]
fn the_pages_of_a_drawing_share_a_scale_or_differ() {
    let ten = Scale::of(1.0, 10.0);
    assert!(ten.is_some());
    let shared = |pages: &[Option<(f64, f64)>]| Shared::of(&drawing(pages));
    assert_eq!(shared(&[Some((1.0, 10.0))]), Shared::One(ten));
    assert_eq!(shared(&[Some((1.0, 10.0)), Some((2.0, 20.0))]), Shared::One(ten));
    assert_eq!(shared(&[Some((1.0, 1.0)), None]), Shared::One(None));
    assert_eq!(shared(&[Some((1.0, 10.0)), None]), Shared::Differs);
    assert_eq!(shared(&[None, Some((1.0, 10.0))]), Shared::Differs);
    assert_eq!(Shared::Differs.scale(), None);
}
