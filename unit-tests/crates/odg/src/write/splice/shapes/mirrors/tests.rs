use super::*;

fn element(attrs: &[(&str, &str)]) -> RawElement {
    RawElement { name: "draw:enhanced-geometry".into(), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: Vec::new() }
}

fn says(el: &RawElement) -> ((bool, bool), f64) {
    let text = el.attrs.get("draw:text-rotate-angle").and_then(angle_degrees).unwrap_or(0.0);
    (mirrors_of(el), text_turn_beside_flips(text, mirrors_of(el).0, mirrors_of(el).1))
}

/// An element that says the shape's mirrors and text turn already is written as it was.
#[test]
fn an_element_that_says_the_flips_already_is_left_alone() {
    let el = element(&[("svg:viewBox", "0 0 1 1"), ("draw:mirror-horizontal", "true")]);
    assert_eq!(mirrored(&el, (true, false), Some(0.0)), None);
    assert_eq!(mirrored(&element(&[]), (false, false), Some(0.0)), None);
}

/// Each flip is written on the element, and the reader's reading of the result is the flip and the text turn asked for, whatever the element said before.
#[test]
fn the_mirrors_and_the_text_turn_written_are_the_ones_the_reader_reads_back() {
    let starts = [
        element(&[]),
        element(&[("draw:mirror-horizontal", "true")]),
        element(&[("draw:mirror-vertical", "true"), ("draw:text-rotate-angle", "30")]),
        element(&[("draw:mirror-horizontal", "false"), ("draw:mirror-vertical", "true"), ("draw:text-rotate-angle", "-90")]),
        element(&[("draw:mirror-horizontal", "yes"), ("draw:text-rotate-angle", "180")]),
    ];
    for el in &starts {
        for fx in [false, true] {
            for fy in [false, true] {
                for txt in [0.0, 30.0, -90.0, 180.0, 135.0] {
                    let made = mirrored(el, (fx, fy), Some(txt));
                    let made = made.as_ref().unwrap_or(el);
                    let (flips, text) = says(made);
                    assert_eq!(flips, (fx, fy), "{el:?} {fx} {fy} {txt}");
                    assert!(same_turn(text, txt), "{el:?} flips {fx} {fy}: the text reads {text}, wanted {txt}");
                }
            }
        }
    }
}

/// The attributes the element holds besides its mirrors and text turn, and its children, are written as they were; a mirror it did not hold is added and one it held is changed in place.
#[test]
fn the_rest_of_the_element_is_kept_and_a_held_mirror_is_changed_in_place() {
    let el = element(&[("svg:viewBox", "0 0 21600 21600"), ("draw:mirror-horizontal", "true"), ("draw:type", "non-primitive")]);
    let made = mirrored(&el, (false, true), Some(0.0)).unwrap();
    let names: Vec<(&str, &str)> = made.attrs.iter().collect();
    assert_eq!(
        names,
        [
            ("svg:viewBox", "0 0 21600 21600"),
            ("draw:mirror-horizontal", "false"),
            ("draw:type", "non-primitive"),
            ("draw:mirror-vertical", "true"),
            ("draw:text-rotate-angle", "180"),
        ]
    );
}

/// An element with no prefix gets the drawing namespace declared on it, under `draw` or the first of `draw1` and on that is free; one that needs no mirror is not touched.
#[test]
fn an_element_with_no_prefix_is_given_a_declaration_with_its_mirrors() {
    let bare = RawElement { name: "enhanced-geometry".into(), attrs: RawAttrs::new(), children: Vec::new() };
    assert_eq!(mirrored(&bare, (false, false), Some(0.0)), None);
    let made = mirrored(&bare, (true, false), Some(0.0)).unwrap();
    let attrs: Vec<(&str, &str)> = made.attrs.iter().collect();
    assert_eq!(attrs, [("xmlns:draw", DRAW_URI), ("draw:mirror-horizontal", "true")]);
    assert_eq!(mirrors_of(&made), (true, false));
    // `draw` is another namespace's on the element: the next free one.
    let taken = RawElement { name: "enhanced-geometry".into(), attrs: RawAttrs::from_pairs([("xmlns:draw", "urn:other")]), children: Vec::new() };
    let made = mirrored(&taken, (false, true), Some(0.0)).unwrap();
    assert!(made.attrs.iter().any(|(k, v)| k == "xmlns:draw1" && v == DRAW_URI), "{made:?}");
}

/// An object the reader reads no text from keeps its text turn as it was.
#[test]
fn an_object_gets_its_mirrors_and_keeps_its_text_turn() {
    let el = element(&[("draw:text-path", "true"), ("draw:text-rotate-angle", "30")]);
    assert!(is_object(&el), "a fontwork");
    assert!(!is_object(&element(&[("draw:extrusion", "true")])), "an extrusion is an ordinary custom shape");
    let made = mirrored(&el, (true, true), None).unwrap();
    assert_eq!(made.attrs.get("draw:text-rotate-angle"), Some("30"));
    assert_eq!(mirrors_of(&made), (true, true));
}

/// The text turn written is the inverse of the reader's.
#[test]
fn the_file_text_turn_is_the_inverse_of_the_readers() {
    for fx in [false, true] {
        for fy in [false, true] {
            for txt in [-179.0, -90.0, 0.0, 30.0, 90.0, 179.0, 180.0] {
                let file = file_text_turn(txt, fx, fy);
                assert!(same_turn(text_turn_beside_flips(file, fx, fy), txt), "{fx} {fy} {txt}: {file}");
                assert!(file > -180.0 && file <= 180.0, "{file}");
            }
        }
    }
}
