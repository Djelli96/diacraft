//! S-R2 and S-R6: a drawing whose background page holds an instance of a master named as one of
//! the reference's designs shows that design, and None takes it off with its page. The drawings are made here, as a file that holds the reference's master would read.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Master, Row, Rows, Section, Shape, ShapeList, Sheet, Value};

use super::super::{Family, set_design, shown};
use crate::draw::{add_background_page, page_mut, set_background};

/// A shape whose `User.Background` holds `kind`, or none when `kind` is `None`.
fn with_background_row(id: u32, kind: Option<f64>) -> Shape {
    let sections = kind
        .map(|k| {
            let row = Row {
                name: Some(Arc::from("Background")),
                cells: [(CellName::new("Value"), Cell::constant(Value::from_text(&k.to_string())))].into_iter().collect(),
                ..Row::default()
            };
            vec![Arc::new(Section { rows: Rows::from(vec![Arc::new(row)]), ..Section::new("User", None) })]
        })
        .unwrap_or_default();
    Shape { sheet: Arc::new(Sheet { sections, ..Sheet::default() }), ..Shape::new(id) }
}

/// A drawing whose first page names a background page that holds one instance of a master called `name`, whose shape's `User.Background` is `kind`. → the drawing and its two pages.
fn drawing(name: &str, kind: Option<f64>) -> (Document, u32, u32) {
    let mut doc = Document::new_blank();
    let page = doc.first_foreground_page().unwrap().id;
    let back = add_background_page(&mut doc, None).unwrap();
    set_background(&mut doc, page, Some(back)).unwrap();
    let master = Master {
        id: 40,
        name: Some(Arc::from(name)),
        name_u: Some(Arc::from(name)),
        shapes: ShapeList::from_vec(vec![Arc::new(with_background_row(5, kind))]),
        ..Master::default()
    };
    doc.masters.push(Arc::new(master));
    let instance = Shape { master: Some(40), ..Shape::new(1) };
    page_mut(&mut doc, back).unwrap().push_shape(Arc::new(instance));
    (doc, page, back)
}

#[test]
fn a_background_page_holding_a_reference_background_shows_it_and_none_takes_it_off_with_its_page() {
    for key in super::BACKGROUND_KEYS {
        let (mut doc, page, back) = drawing(key, Some(0.0));
        let said = shown(&doc, page);
        assert_eq!(said.background.as_deref(), Some(key), "{key}");
        assert_eq!(said.background_page, Some(back));
        assert_eq!(said.border, None);
        let applied = set_design(&mut doc, page, Family::Background, None, 0).unwrap();
        assert!(applied.changed, "{key}");
        assert!(doc.page(back).is_none(), "{key}: the page goes with it");
        assert_eq!(doc.page(page).unwrap().back_page, None);
    }
}

#[test]
fn a_reference_border_is_the_pages_border_and_a_second_copy_of_its_master_is_too() {
    let (doc, page, _) = drawing("Classic.12", Some(2.0));
    assert_eq!(shown(&doc, page).border.as_deref(), Some("Classic"));
    for key in super::BORDER_KEYS {
        let (doc, page, _) = drawing(key, Some(2.0));
        assert_eq!(shown(&doc, page).border.as_deref(), Some(key), "{key}");
    }
}

#[test]
fn a_design_of_diacrafts_own_replaces_a_reference_design() {
    let (mut doc, page, back) = drawing("World", Some(0.0));
    set_design(&mut doc, page, Family::Background, Some("tidal-fold"), 0).unwrap();
    assert_eq!(shown(&doc, page).background.as_deref(), Some("tidal-fold"));
    assert!(doc.page(back).unwrap().shapes.iter().all(|s| s.master.is_none()), "the reference's shape went");
}

#[test]
fn a_master_of_another_name_or_kind_is_no_design() {
    for (name, kind) in [("Solid", None), ("Solid", Some(2.0)), ("Classic", Some(0.0)), ("Rectangle", Some(0.0)), ("World.x", Some(0.0))] {
        let (doc, page, _) = drawing(name, kind);
        let said = shown(&doc, page);
        assert_eq!((said.background, said.border), (None, None), "{name} {kind:?}");
    }
}
