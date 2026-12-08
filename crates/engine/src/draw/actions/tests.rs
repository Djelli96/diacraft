//! Held against its formulas: only the one call of an application command DiaCraft knows runs, whatever a file puts in a menu row, and the order of any sort keys is total.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use diacraft_doc::{Cell, CellAddr, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use proptest::prelude::*;

use super::{Effect, MAX_ACTIONS, command_id, menu, order, sort_key};

/// A shape of `n` rows, each with a long label, an action formula far longer than a call needs and cells with no saved value that name one another, as a file written to hang a reader would.
fn hostile_rows(n: usize) -> diacraft_doc::Document {
    let mut shape = ShapeBuilder::new(1).cell("Width", "1").cell("Height", "1");
    let long = "x".repeat(20_000);
    let call = format!("DOCMD({}1)", "1+".repeat(8_000));
    for i in 0..n {
        let name = format!("R{i}");
        let at = |cell: &str| CellAddr::in_row("Actions", None, RowKey::name(&name), cell);
        let cycle = |cell: &str, formula: String| (at(cell), Cell::with_formula(&formula, None));
        shape = shape
            .set(at("Menu"), Cell::constant(diacraft_doc::Value::from_text(&long)).with_unit("STR"))
            .set(at("Action"), Cell::with_formula(&call, None));
        for (addr, cell) in [
            cycle("SortKey", format!("Actions.{name}.SortKey&Actions.R{}.SortKey", (i + 1) % n.max(1))),
            cycle("Disabled", format!("Actions.{name}.Checked")),
            cycle("Checked", format!("Actions.{name}.Disabled")),
            cycle("Invisible", format!("Actions.R{}.Invisible", (i + 1) % n.max(1))),
        ] {
            shape = shape.set(addr, cell);
        }
    }
    DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()
}

#[test]
fn a_hostile_menu_is_read_within_its_budget() {
    let doc = hostile_rows(MAX_ACTIONS);
    let started = std::time::Instant::now();
    let items = menu(&doc, 1, 1).unwrap();
    assert!(started.elapsed().as_secs() < 10, "{:?}", started.elapsed());
    assert!(items.len() <= MAX_ACTIONS);
    for item in &items {
        assert!(item.label.chars().count() <= 256, "the label is cut");
        assert!(!item.enabled(), "a formula past the length of a call runs nothing");
    }
    let past = hostile_rows(MAX_ACTIONS + 1);
    let started = std::time::Instant::now();
    assert!(menu(&past, 1, 1).unwrap_err().message.contains("256"));
    assert!(started.elapsed().as_secs() < 5, "refused before a row is read: {:?}", started.elapsed());
}

proptest! {
    #[test]
    fn no_text_is_read_as_a_command_unless_it_calls_docmd(text in "[A-Za-z0-9()+\\-,.\"'!=& ]{0,80}") {
        if command_id(&text).is_some() {
            prop_assert!(text.to_ascii_uppercase().contains("DOCMD"), "{text}");
        }
    }

    #[test]
    fn a_plain_call_gives_its_number(id in any::<u32>(), lead in prop::sample::select(vec!["", "=", "= "])) {
        prop_assert_eq!(command_id(&format!("{lead}DOCMD({id})")), Some(id));
    }

    #[test]
    fn a_formula_of_any_characters_is_no_panic(text in "\\PC{0,300}") {
        let _ = command_id(&text);
        let _ = sort_key(&text);
    }
}

#[test]
fn a_command_id_is_read_from_the_one_plain_call_and_nothing_else() {
    for (formula, id) in [("DOCMD(1312)", 1312), ("docmd(1057)", 1057), ("=DOCMD( 1058 )", 1058), ("DOCMD(0)", 0), ("DOCMD(4294967295)", u32::MAX)] {
        assert_eq!(command_id(formula), Some(id), "{formula}");
    }
    for formula in [
        "",
        "0",
        "DOCMD",
        "DOCMD()",
        "DOCMD(,)",
        "DOCMD(1,2)",
        "DOCMD(-1)",
        "DOCMD(1.5)",
        "DOCMD(1312 IN)",
        "DOCMD(\"1312\")",
        "DOCMD(Width)",
        "DOCMD(1312)+0",
        "-DOCMD(1312)",
        "DOCMD(1312)&\"x\"",
        "IF(1,DOCMD(1312))",
        "RUNADDON(\"x\")",
        "CALLTHIS(\"x\")",
        "RUNMACRO(\"x\")",
        "SETF(GetRef(Width),9)",
        "\"DOCMD(1312)\"",
        "Sheet.1!DOCMD(1312)",
        "DOCMD(4294967296)",
        "DOCMD(1e400)",
        "DOCMD(",
        "DOCMD(1312) DOCMD(1312)",
    ] {
        assert_eq!(command_id(formula), None, "{formula}");
    }
}

#[test]
fn a_formula_past_the_length_a_call_needs_is_not_parsed() {
    let long = format!("DOCMD(1312){}", " ".repeat(1_000_000));
    let started = std::time::Instant::now();
    for _ in 0..1_000 {
        assert_eq!(command_id(&long), None);
    }
    assert!(started.elapsed().as_secs() < 5, "refused by its length: {:?}", started.elapsed());
    let nested = format!("{}1{}", "(".repeat(120), ")".repeat(120));
    assert_eq!(command_id(&nested), None);
}

#[test]
fn the_ids_have_commands_only_where_one_is_ours() {
    assert_eq!(Effect::of_command_id(1312), Some(Effect::ShapeData));
    assert_eq!(Effect::of_command_id(1057), Some(Effect::FlipVertical));
    assert_eq!(Effect::of_command_id(1058), Some(Effect::FlipHorizontal));
    for id in [0, 1, 1009, 1065, 2499, 64_999, u32::MAX] {
        assert_eq!(Effect::of_command_id(id), None, "{id}");
    }
}

#[test]
fn sort_keys_have_a_total_order() {
    let keys = ["", "0", "1", "10", "9", "2.5", "-1", "a", "B", "5x", " 7 ", "nan", "inf", "!", "~", "1e3", "Z"];
    let made: Vec<_> = keys.iter().map(|k| sort_key(k)).collect();
    for a in &made {
        for b in &made {
            assert_eq!(order(a, b), order(b, a).reverse(), "{a:?} {b:?}");
            for c in &made {
                if order(a, b).is_le() && order(b, c).is_le() {
                    assert!(order(a, c).is_le(), "{a:?} <= {b:?} <= {c:?}");
                }
            }
        }
    }
    // Numbers by value, an empty key as 0, then text in any letter case.
    let mut sorted = ["10", "b", "9", "", "A"].map(sort_key).to_vec();
    sorted.sort_by(order);
    assert_eq!(format!("{sorted:?}"), "[Number(0.0), Number(9.0), Number(10.0), Text(\"a\"), Text(\"b\")]");
}
