//! Any bytes, and any markup inside a shape of a drawing, through the reader of the legacy XML drawing format. A refusal and an import are both right answers; what is checked is that
//! there is one, that a file the sniff does not know is refused, and that an import keeps to the limits it was read with.
#![no_main]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeList};
use diacraft_vdx::{Limits, read, sniff};
use libfuzzer_sys::fuzz_target;

/// The most shapes a read makes here.
const SHAPES: usize = 200;

/// Limits that a file of a few kilobytes can pass.
fn limits() -> Limits {
    Limits {
        memory: 64 * 1024 * 1024,
        shapes: SHAPES,
        cells: 4_000,
        pages: 20,
        masters: 20,
        styles: 20,
        group_depth: 8,
        binary_bytes: 4_096,
        all_binary_bytes: 16_384,
        text: 1_000,
        ..Limits::default()
    }
}

fn count(shapes: &ShapeList) -> usize {
    let mut waiting: Vec<&Shape> = shapes.iter().map(Arc::as_ref).collect();
    let mut found = 0;
    while let Some(shape) = waiting.pop() {
        found += 1;
        waiting.extend(shape.children.iter().map(Arc::as_ref));
    }
    found
}

fn check(bytes: &[u8]) {
    let Ok(imported) = read(bytes, &limits()) else { return };
    assert!(sniff(bytes), "a file that is read is one the sniff knows");
    let (doc, _report) = imported.into_parts();
    let drawn: usize = doc.pages.iter().map(|page| count(&page.shapes)).chain(doc.masters.iter().map(|master| count(&master.shapes))).sum();
    assert!(drawn <= SHAPES && doc.pages.len() <= 20 && doc.masters.len() <= 20);
}

fuzz_target!(|input: &[u8]| {
    check(input);
    for (before, after) in [
        (&b"<VisioDocument><Masters><Master ID='2'><Shapes><Shape ID='5'/></Shapes></Master></Masters><Pages><Page ID='1'><Shapes><Shape ID='1' Master='2'>"[..], &b"</Shape></Shapes></Page></Pages></VisioDocument>"[..]),
        (b"<VisioDocument>", b"</VisioDocument>"),
    ] {
        check(&[before, input, after].concat());
    }
});
