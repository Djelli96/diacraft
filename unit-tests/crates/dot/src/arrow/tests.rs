use super::{Mark, mark, wanted_base};

#[test]
fn every_name_has_the_mark_of_the_table() {
    let table = [
        ("normal", 4, false),
        ("onormal", 16, false),
        ("empty", 16, false),
        ("inv", 27, true),
        ("dot", 10, false),
        ("odot", 20, false),
        ("box", 11, false),
        ("obox", 21, false),
        ("diamond", 22, true),
        ("odiamond", 22, false),
        ("ediamond", 22, false),
        ("tee", 24, false),
        ("vee", 5, false),
        ("open", 5, false),
        ("halfopen", 5, true),
        ("lnormal", 4, true),
        ("crow", 27, true),
        ("curve", 0, true),
        ("none", 0, false),
        ("normalnormal", 39, false),
        ("onormalonormal", 40, false),
        ("invdot", 27, true),
    ];
    for (name, code, approximate) in table {
        assert_eq!(mark(name), Some(Mark { code, approximate }), "{name}");
    }
}

#[test]
fn a_name_holds_one_to_four_shapes() {
    assert_eq!(mark("nonenormal"), Some(Mark { code: 4, approximate: true }), "`none` takes a place");
    assert_eq!(mark("nonenone"), Some(Mark { code: 0, approximate: false }));
    assert_eq!(mark("icurvetee"), Some(Mark { code: 0, approximate: true }), "the first shape is lost");
    assert_eq!(mark("dotdotdotdot"), Some(Mark { code: 10, approximate: true }));
    for none in ["", "foo", "Normal", "normalx", "o", "dotdotdotdotdot", "oonormal", "\u{e9}"] {
        assert_eq!(mark(none), None, "{none}");
    }
}

#[test]
fn the_wanted_base_takes_the_weight_of_the_line_off() {
    assert!((wanted_base(1.0, 1.0) - (10.0 / 144.0 - 1.0 / 72.0)).abs() < 1e-12);
    assert!(wanted_base(1.0, 3.0) < wanted_base(1.0, 1.0));
}
