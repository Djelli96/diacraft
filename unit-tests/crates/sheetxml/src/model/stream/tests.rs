use std::sync::Arc;

use diacraft_doc::{Page, Shape, ShapeList};

use super::*;
use crate::model::MemBlobs;

fn page_of(n: u32) -> Page {
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec(
        (1..=n)
            .map(|i| {
                let mut s = Shape::new(i);
                s.name = Some(Arc::from("n"));
                Arc::new(s)
            })
            .collect(),
    );
    page
}

/// A page made as a stream with at most `part` items in all and `child` in one child: its items, or the refusal.
fn made(page: &Page, child: u64, part: u64) -> Result<u64, CodecError> {
    let mut blobs = MemBlobs::new();
    let mut enc = Encoder::new(&mut blobs);
    let cap = ChildCap { items: child, what: "XML items in one element of a part", max: child, part };
    let mut sink = ByteSink::new(u64::MAX, ("bytes in one part as written", u64::MAX));
    enc.page_stream(page, Some(cap), &mut sink)
}

#[test]
fn a_part_made_as_a_stream_is_held_to_the_items_a_part_may_have_in_all_though_each_child_is_small() {
    // The format allows a part so many items (6.1), and a page that a reader opens child by child is still one part: its children are small, and it is refused when
    // their sum passes the part's cap, in the words of the part.
    let page = page_of(200);
    let items = made(&page, 1_000, u64::MAX).expect("a page with no cap for the part");
    assert!(items > 400, "each shape is an element with its attributes: {items}");
    assert_eq!(made(&page, 1_000, items), Ok(items), "at exactly the items it has, it is made");
    assert_eq!(
        made(&page, 1_000, items - 1),
        Err(CodecError::Limit { what: "XML items in one part", max: items - 1 }),
        "one item fewer, it is refused"
    );
    // The child's cap is the child's: a part of many small children is not refused by it.
    assert!(made(&page, 40, u64::MAX).is_ok());
    assert_eq!(made(&page, 1, u64::MAX), Err(CodecError::Limit { what: "XML items in one element of a part", max: 1 }));
}
