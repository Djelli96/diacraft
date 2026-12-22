use diacraft_doc::{Page, Shape, ShapeList};

use super::*;
use crate::model::MemBlobs;

/// A page of `n` shapes that each have a name: a few items each.
fn page_of(n: u32) -> Page {
    let mut page = Page::new(1, "P");
    let shapes = (1..=n)
        .map(|i| {
            let mut s = Shape::new(i);
            s.name = Some(Arc::from("n"));
            Arc::new(s)
        })
        .collect();
    page.shapes = ShapeList::from_vec(shapes);
    page
}

fn items_of(page: &Page) -> u64 {
    let mut blobs = MemBlobs::new();
    Encoder::new(&mut blobs).page_part(page).map(|(_, items)| items).unwrap_or(0)
}

/// An encode of `doc` held to `max` items between the parts and `part` for each, with no cap of bytes that matters.
fn items_caps(doc: &Document, max: u64, part: u64) -> Result<Encoded, CodecError> {
    let caps = Caps {
        total_items: max,
        total_items_error: ("items held at once", max),
        part_items: part,
        total_bytes: u64::MAX,
        total_bytes_error: ("bytes held at once", u64::MAX),
        part_bytes: u64::MAX,
    };
    encode_capped(doc, &mut MemBlobs::new(), caps)
}

#[test]
fn the_trees_held_at_once_are_refused_while_the_part_that_passes_the_total_is_made_and_the_document_part_is_finished_under_its_own_cap() {
    // A total of items over every part, and a cap for one part. The cap of a part is what is left of the total, and the document part, whose
    // native attributes are counted when it is finished, is finished under the cap it was made with and not the room that is left for another part.
    let mut doc = Document::empty();
    let page = page_of(6);
    // As many native attributes on the document element as the page has items, so that the document part, finished, is as many items as the total allows and
    // more than the room that is left for a part after the last page.
    let native: Vec<(String, String)> = (0..items_of(&page)).map(|i| (format!("f{i}"), "1".to_owned())).collect();
    doc.pages.push(Arc::new(page));
    doc.ext.make_mut().native.raw = diacraft_doc::RawAttrs::from_pairs(native);
    let mut blobs = MemBlobs::new();
    let (document_items, page_items) = {
        let mut enc = Encoder::new(&mut blobs);
        let (_, d) = enc.document_part(&doc).unwrap();
        let (_, p) = enc.page_part(&doc.pages.get(0).unwrap().clone()).unwrap();
        (d, p)
    };
    let total = document_items + page_items;
    let held = |max: u64, part: u64| items_caps(&doc, max, part);
    // The total is enough, and one item fewer is refused at the page that passes it, in the words given and with the total as the figure.
    assert!(held(total, 1_000_000).is_ok(), "the total of the parts");
    assert_eq!(held(total - 1, 1_000_000).err(), Some(CodecError::Limit { what: "items held at once", max: total - 1 }));
    // A cap for one part refuses the part that passes it, whatever the total.
    assert_eq!(held(u64::MAX, page_items - 1).err(), Some(CodecError::Limit { what: "XML items in one part", max: page_items - 1 }));
    assert!(held(u64::MAX, page_items.max(document_items + page_items)).is_ok());
}

#[test]
fn a_total_that_is_the_cap_of_one_part_says_the_part_when_the_document_part_passes_it() {
    // When what is left of the total is exactly what one part may have, the part is what is refused, and it is said so (the less is the total's words).
    let mut doc = Document::empty();
    let colors: Vec<diacraft_doc::ColorEntry> = (0..40).map(|ix| diacraft_doc::ColorEntry { ix, rgb: Arc::from("#000000") }).collect();
    doc.colors = Arc::new(colors);
    let out = items_caps(&doc, 60, 60);
    assert_eq!(out.err(), Some(CodecError::Limit { what: "XML items in one part", max: 60 }));
    let out = items_caps(&doc, 60, 61);
    assert_eq!(out.err(), Some(CodecError::Limit { what: "items held at once", max: 60 }), "a part may have more than is left of the total");
}

#[test]
fn an_element_a_text_and_a_string_count_toward_the_bytes_a_part_may_have_and_the_part_is_refused_past_the_figure_and_not_at_it() {
    let words = |max: u64| CodecError::Limit { what: "bytes in one part as written", max };
    let made = |cap: u64| {
        let mut blobs = MemBlobs::new();
        let mut enc = Encoder::new(&mut blobs);
        enc.set_byte_cap(cap, "bytes in one part as written", cap);
        let mut parent = enc.elem("x");
        let mut child = enc.elem("y");
        child.attrs.push(("k".to_owned(), "v".repeat(60)));
        // The element's own bytes at the least: its name and the marks round it, and each attribute's name, value and the marks.
        let own = element_floor(&child);
        assert_eq!(own, (child.name.len() + 3 + 1 + 60 + 4) as u64);
        let added = enc.add(&mut parent, child);
        (own, added, enc.part_bytes())
    };
    let (own, added, counted) = made(u64::MAX);
    assert_eq!((added, counted), (Ok(()), own));
    // At the figure the element is added, and a byte under it is refused, in the words given and with the figure.
    assert_eq!(made(own).1, Ok(()));
    assert_eq!(made(own - 1).1, Err(words(own - 1)));
    // A text counts its bytes, and a string is guarded before it is copied.
    let mut blobs = MemBlobs::new();
    let mut enc = Encoder::new(&mut blobs);
    enc.set_byte_cap(10, "bytes in one part as written", 10);
    let mut parent = enc.elem("x");
    assert_eq!(enc.add_text(&mut parent, "0123456789".to_owned()), Ok(()));
    assert_eq!(enc.add_text(&mut parent, "x".to_owned()), Err(words(10)));
    let mut blobs = MemBlobs::new();
    let mut enc = Encoder::new(&mut blobs);
    enc.set_byte_cap(10, "bytes in one part as written", 10);
    let mut e = enc.elem("x");
    assert_eq!(enc.put_str(&mut e, "n", &"s".repeat(11)), Err(words(10)), "a string past the figure is refused before it is copied");
    assert!(e.attrs.is_empty(), "and nothing was made of it");
    assert_eq!(enc.put_str(&mut e, "n", &"s".repeat(10)), Ok(()));
}

#[test]
fn the_bytes_of_the_parts_held_at_once_bind_when_what_is_left_of_the_total_is_less_than_a_part_may_be_and_a_part_cap_binds_otherwise() {
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(page_of(6)));
    let mut second = page_of(6);
    second.id = 2;
    doc.pages.push(Arc::new(second));
    let caps = |total: u64, part: u64| Caps {
        total_items: u64::MAX,
        total_items_error: ("items held at once", u64::MAX),
        part_items: u64::MAX,
        total_bytes: total,
        total_bytes_error: ("bytes held at once", total),
        part_bytes: part,
    };
    let held = |total: u64, part: u64| encode_capped(&doc, &mut MemBlobs::new(), caps(total, part)).err();
    // The least total that holds every part (the part's own cap not in the way): one byte less is refused as the total, with the figure given.
    let (mut lo, mut hi) = (0u64, 1u64 << 22);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if held(mid, u64::MAX).is_none() { hi = mid } else { lo = mid + 1 }
    }
    let total = lo;
    assert!(total > 0 && held(total, u64::MAX).is_none());
    assert_eq!(held(total - 1, u64::MAX), Some(CodecError::Limit { what: "bytes held at once", max: total - 1 }));
    // The bytes of the document part and of a page, as they are counted.
    let (document, page) = {
        let mut blobs = MemBlobs::new();
        let mut enc = Encoder::new(&mut blobs);
        enc.document_part(&doc).unwrap();
        let document = enc.part_bytes();
        enc.page_part(&doc.pages.get(0).unwrap().clone()).unwrap();
        (document, enc.part_bytes())
    };
    // A part that may be no more than a page less one byte, in a total that has exactly that much room for the first page: it is the part's cap that refuses it,
    // said as a part's, and not the total.
    let part = page - 1;
    assert_eq!(held(document + part, part), Some(CodecError::Limit { what: "bytes in one part as written", max: part }));
    // And a part that may be as much as a page, in a total with room for less, is refused as the total.
    assert_eq!(held(document + page - 1, page), Some(CodecError::Limit { what: "bytes held at once", max: document + page - 1 }));
}

#[test]
fn a_part_is_refused_past_the_item_cap_and_not_at_it() {
    let page = page_of(20);
    let items = items_of(&page);
    assert!(items > 40, "{items}");
    // Every cap below what the part holds refuses it, whatever the steps the items are counted in, and the cap at what it holds does not.
    for cap in 1..=items {
        let mut blobs = MemBlobs::new();
        let mut enc = Encoder::new(&mut blobs);
        enc.set_cap(cap, "XML items in one part", cap);
        let out = enc.page_part(&page);
        if cap < items {
            assert!(matches!(out, Err(CodecError::Limit { what: "XML items in one part", max }) if max == cap), "cap {cap} of {items}");
        } else {
            assert!(out.is_ok(), "cap {cap}");
        }
    }
}

#[test]
fn each_part_starts_its_count_and_its_shapes_again() {
    let page = page_of(20);
    let items = items_of(&page);
    let mut blobs = MemBlobs::new();
    let mut enc = Encoder::new(&mut blobs);
    enc.cap = items;
    for _ in 0..3 {
        assert_eq!(enc.page_part(&page).map(|(_, n)| n).ok(), Some(items));
    }
    // The shapes of a part are counted from none: a part that comes after one that used the cap up is not refused.
    enc.shapes = MAX_SHAPES_PER_PAGE;
    enc.cap = u64::MAX;
    assert!(enc.page_part(&page).is_ok());
}

#[test]
fn a_part_holds_the_most_shapes_the_model_does_and_no_more() {
    let one = Shape::new(1);
    let mut blobs = MemBlobs::new();
    let mut enc = Encoder::new(&mut blobs);
    enc.begin_part();
    enc.shapes = MAX_SHAPES_PER_PAGE - 1;
    assert!(enc.shape(&one, 1).is_ok(), "the last shape the model allows");
    assert!(matches!(enc.shape(&one, 1), Err(CodecError::Limit { what: "shapes in a part", .. })));
    assert!(matches!(enc.shape(&one, 1), Err(CodecError::Limit { what: "shapes in a part", .. })));
    // And the depth: the 200th level is the last.
    let mut blobs = MemBlobs::new();
    let mut enc = Encoder::new(&mut blobs);
    assert!(enc.shape(&one, MAX_SHAPE_DEPTH).is_ok());
    assert!(matches!(enc.shape(&one, MAX_SHAPE_DEPTH + 1), Err(CodecError::Limit { what: "levels of nested shapes", .. })));
}

/// A master of `n` shapes and a document of a master and a page: each part is counted from its own start, whatever came before it in the encoder.
#[test]
fn a_master_and_a_document_part_start_their_count_afresh() {
    let page = page_of(20);
    let master = Master { shapes: page.shapes.clone(), ..Master::default() };
    let mut blobs = MemBlobs::new();
    let master_items = Encoder::new(&mut blobs).master_part(&master).map(|(_, n)| n).unwrap_or(0);
    assert!(master_items > 40, "{master_items}");
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(page.clone()));
    let doc_items = Encoder::new(&mut blobs).document_part(&doc).map(|(_, n)| n).unwrap_or(0);
    assert!(doc_items > 1, "{doc_items}");
    // A part that comes after one that used a good deal of the cap, with a cap of exactly what the part holds: not refused.
    let mut enc = Encoder::new(&mut blobs);
    enc.cap = u64::MAX;
    assert!(enc.page_part(&page).is_ok());
    enc.cap = master_items;
    assert_eq!(enc.master_part(&master).map(|(_, n)| n).ok(), Some(master_items));
    let mut enc = Encoder::new(&mut blobs);
    enc.cap = u64::MAX;
    assert!(enc.page_part(&page).is_ok());
    enc.cap = doc_items;
    assert_eq!(enc.document_part(&doc).map(|(_, n)| n).ok(), Some(doc_items));
}

/// What a newer build wrote on the document element is written back as items: a text, a comment and an instruction one each, and an element one and one
/// for each attribute, with what is in it.
#[test]
fn each_kept_node_the_native_slot_writes_back_is_an_item_of_the_part() {
    use diacraft_doc::{Passthrough, Placed, RawElement, RawNode};
    let element = |attrs: &[(&str, &str)], children: Vec<RawNode>| {
        RawNode::Element(RawElement { name: Arc::from("q:e"), attrs: diacraft_doc::RawAttrs::from_pairs(attrs.iter().copied()), children })
    };
    let nodes = [
        (RawNode::Text(Arc::from("t")), 1),
        (RawNode::Comment(Arc::from("c")), 1),
        (RawNode::Pi { target: Arc::from("p"), data: Arc::from("d") }, 1),
        (element(&[], Vec::new()), 1),
        (element(&[("xmlns:q", "urn:q"), ("a", "1")], Vec::new()), 3),
        (element(&[("a", "1")], vec![RawNode::Text(Arc::from("t")), element(&[], Vec::new())]), 4),
    ];
    for (node, cost) in nodes {
        let mut doc = Document::empty();
        doc.ext.make_mut().native.kept = Passthrough::from_nodes(vec![Placed { after: 0, node }]);
        for (room, fits) in [(cost - 1, false), (cost, true)] {
            let mut blobs = MemBlobs::new();
            let mut enc = Encoder::new(&mut blobs);
            let (mut root, items) = enc.document_part(&doc).expect("a document part");
            enc.cap = items + room;
            assert_eq!(enc.finish_document(&mut root, &doc).is_ok(), fits, "{doc:?} with room for {room}");
        }
    }
}

#[test]
fn the_native_attributes_of_the_document_element_are_items_of_its_part_and_the_cap_holds_them() {
    let mut doc = Document::empty();
    doc.ext.make_mut().native.raw = diacraft_doc::RawAttrs::from_pairs([("a", "1"), ("b", "2"), ("c", "3")]);
    let mut blobs = MemBlobs::new();
    let mut enc = Encoder::new(&mut blobs);
    let (mut root, items) = enc.document_part(&doc).expect("a document part");
    // Three attributes more than the part held: the cap one short refuses them, the cap at them does not.
    enc.cap = items + 2;
    assert!(matches!(enc.finish_document(&mut root, &doc), Err(CodecError::Limit { what: "XML items in one part", .. })));
    let mut blobs = MemBlobs::new();
    let mut enc = Encoder::new(&mut blobs);
    let (mut root, items) = enc.document_part(&doc).expect("a document part");
    enc.cap = items + 3;
    assert_eq!(enc.finish_document(&mut root, &doc).ok(), Some(items + 3));
}
