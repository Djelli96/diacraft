use std::collections::{BTreeMap, BTreeSet};

use diacraft_opc::xml::{El, parse};
use diacraft_opc::{Limits, Package};

use super::*;

const LETTER: (f64, f64) = (11.0, 8.5);

fn slide<'a>(title: &'a str, png: &'a [u8]) -> Slide<'a> {
    Slide { title, description: title, size: LETTER, hidden: false, png }
}

fn read(bytes: &[u8]) -> Package {
    Package::read(bytes, &Limits::default()).unwrap()
}

fn tree(package: &Package, part: &str) -> El {
    parse(package.part(part).unwrap()).unwrap()
}

/// Every element of a tree, the root first.
fn all(root: &El) -> Vec<&El> {
    let mut found = vec![root];
    let mut at = 0;
    while let Some(el) = found.get(at).copied() {
        found.extend(el.elements());
        at += 1;
    }
    found
}

fn four_slides() -> Vec<u8> {
    let custom = vec![CustomProperty { name: "Plot", kind: Some(CustomKind::Text), value: "12 b" }];
    let mut deck = Deck::new(4, &Properties { title: "Plan", custom, ..Properties::default() }).unwrap();
    for (title, hidden) in [("Ground", false), ("Empty", false), ("Draft", true), ("First", false)] {
        deck.add(&Slide { hidden, ..slide(title, title.as_bytes()) }).unwrap();
    }
    deck.finish().unwrap()
}

#[test]
fn each_slide_has_its_image_part_title_and_layout_relationship() {
    let mut deck = Deck::new(2, &Properties::default()).unwrap();
    deck.add(&slide("First <view>", b"one")).unwrap();
    deck.add(&slide("Second & view", b"two")).unwrap();
    let package = read(&deck.finish().unwrap());
    let presentation = package.rels("/ppt/presentation.xml").unwrap();
    assert_eq!(presentation.len(), 5);
    assert!(presentation.items.iter().any(|row| row.target.as_deref() == Some("/ppt/presProps.xml")));
    for (number, escaped_name) in [(1, "First &lt;view&gt;"), (2, "Second &amp; view")] {
        let slide = format!("/ppt/slides/slide{number}.xml");
        let image = format!("/ppt/media/image{number}.png");
        let xml = std::str::from_utf8(package.part(&slide).unwrap()).unwrap();
        assert!(xml.contains(escaped_name));
        assert!(xml.contains("<p:pic>"));
        assert_eq!(package.content_type(&image), Some("image/png"));
        assert_eq!(package.rels(&slide).unwrap().len(), 2);
    }
}

/// Every relationship leads to a part, every part but the relationships is led to and has its type, and the numbers are unique.
#[test]
fn the_package_holds_together() {
    let package = read(&four_slides());
    let parts: BTreeSet<String> = package.parts().filter(|name| !name.ends_with(".rels")).map(str::to_owned).collect();
    let mut reached = BTreeSet::new();
    let mut ids: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for source in std::iter::once("/").chain(parts.iter().map(String::as_str)) {
        for row in &package.rels(source).unwrap().items {
            let target = row.target.clone().expect("every relationship is internal");
            assert!(parts.contains(&target), "{source} leads to {target}, which is no part");
            reached.insert(target);
            assert!(ids.entry(source.to_owned()).or_default().insert(row.id.clone()), "{source} has {} twice", row.id);
        }
    }
    assert_eq!(reached, parts, "every part is led to");
    assert_eq!(parts.len(), 8 + 2 * 4, "the parts of the deck, its slides and their pictures, and no other");
    for part in &parts {
        let office = |kind: &str| format!("application/vnd.openxmlformats-officedocument.{kind}+xml");
        let expected = match part.as_str() {
            "/ppt/presentation.xml" => office("presentationml.presentation.main"),
            "/ppt/presProps.xml" => office("presentationml.presProps"),
            "/ppt/slideMasters/slideMaster1.xml" => office("presentationml.slideMaster"),
            "/ppt/slideLayouts/slideLayout1.xml" => office("presentationml.slideLayout"),
            "/ppt/theme/theme1.xml" => office("theme"),
            "/docProps/app.xml" => office("extended-properties"),
            "/docProps/custom.xml" => office("custom-properties"),
            "/docProps/core.xml" => "application/vnd.openxmlformats-package.core-properties+xml".to_owned(),
            slide if slide.starts_with("/ppt/slides/") => office("presentationml.slide"),
            _ => "image/png".to_owned(),
        };
        assert_eq!(package.content_type(part), Some(expected.as_str()), "{part}");
        if part.ends_with(".png") {
            continue;
        }
        let xml = package.part(part).unwrap();
        assert!(xml.starts_with(b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>"), "{part}");
        let root = tree(&package, part);
        let mut objects = BTreeSet::new();
        for el in all(&root) {
            for name in ["r:id", "r:embed"] {
                if let Some(id) = el.attr(name) {
                    assert!(ids.get(part).is_some_and(|ids| ids.contains(id)), "{part} has no relationship {id}");
                }
            }
            if el.name == "p:cNvPr" {
                assert!(objects.insert(el.attr("id").unwrap().to_owned()), "{part} has an object id twice");
            }
        }
    }
}

#[test]
fn the_numbers_of_the_slides_the_master_and_the_layout_are_in_their_ranges() {
    let package = read(&four_slides());
    let presentation = tree(&package, "/ppt/presentation.xml");
    let numbers = |root: &El, name: &str| -> Vec<u64> {
        all(root).into_iter().filter(|el| el.name == name).map(|el| el.attr("id").unwrap().parse().unwrap()).collect()
    };
    assert_eq!(numbers(&presentation, "p:sldId"), [256, 257, 258, 259]);
    assert_eq!(numbers(&presentation, "p:sldMasterId"), [2_147_483_648]);
    assert_eq!(numbers(&tree(&package, "/ppt/slideMasters/slideMaster1.xml"), "p:sldLayoutId"), [2_147_483_649]);
}

/// The mark is on the slides that have it and on no other, and the counts say so.
#[test]
fn a_hidden_slide_is_marked_and_counted() {
    let package = read(&four_slides());
    for (number, show) in [(1, None), (2, None), (3, Some("0")), (4, None)] {
        assert_eq!(tree(&package, &format!("/ppt/slides/slide{number}.xml")).attr("show"), show, "slide {number}");
    }
    let app = tree(&package, "/docProps/app.xml");
    assert_eq!(app.child("Slides").unwrap().text(), "4");
    assert_eq!(app.child("HiddenSlides").unwrap().text(), "1");
}

#[test]
fn a_deck_is_held_to_its_counts() {
    let none = Properties::default();
    assert!(matches!(Deck::new(0, &none), Err(Error::NoSlides)));
    assert!(matches!(Deck::new(MAX_SLIDES + 1, &none), Err(Error::TooManySlides)));
    assert!(Deck::new(MAX_SLIDES, &none).is_ok());
    let mut deck = Deck::new(1, &none).unwrap();
    assert!(matches!(deck.add(&slide("No picture", b"")), Err(Error::NoPicture)));
    assert!(matches!(deck.add(&Slide { size: (0.0, 1.0), ..slide("No size", b"one") }), Err(Error::NoPicture)));
    deck.add(&slide("One", b"one")).unwrap();
    assert!(matches!(deck.add(&slide("Two", b"two")), Err(Error::Unfinished)));
    assert!(matches!(Deck::new(2, &none).unwrap().finish(), Err(Error::Unfinished)));
}

/// The room is what the finished file may take, and the file never takes more.
#[test]
fn a_deck_past_its_bytes_is_refused_and_one_within_them_is_no_larger() {
    let picture = vec![7_u8; 40_000];
    let most = 100_000;
    let mut deck = Deck::with_room(3, &Properties::default(), most).unwrap();
    deck.add(&slide("One", &picture)).unwrap();
    let full = deck.add(&slide("Two", &picture)).and_then(|()| deck.add(&slide("Three", &picture)));
    assert!(matches!(full, Err(Error::TooLarge)));
    let mut deck = Deck::with_room(1, &Properties::default(), most).unwrap();
    deck.add(&slide("One", &picture)).unwrap();
    assert!(deck.finish().unwrap().len() <= most);
    let long = "x".repeat(most);
    assert!(matches!(Deck::with_room(1, &Properties { title: &long, ..Properties::default() }, most), Err(Error::TooLarge)));
}

#[test]
fn the_same_input_gives_the_same_bytes() {
    assert_eq!(four_slides(), four_slides());
}

#[test]
fn the_words_of_an_error_name_the_limit() {
    assert_eq!(Error::TooManySlides.to_string(), "a presentation holds at most 1000 slides");
    assert_eq!(Error::TooLarge.to_string(), "the presentation would be larger than 512 MiB");
}
