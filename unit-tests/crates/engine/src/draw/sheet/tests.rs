use super::*;

fn literal(text: &str) -> Option<(f64, Unit)> {
    let formula = diacraft_formula::parse(text);
    literal_of(formula.ast.as_ref().unwrap())
}

#[test]
fn master_literal_budget_refusal_preserves_the_session_and_debits_the_shared_steps() {
    use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
    use serde_json::json;

    let master = MasterBuilder::new().shape(ShapeBuilder::new(5).formula("BeginArrow", "10+1", "11"));
    let page = PageBuilder::new().shape(ShapeBuilder::new(10).master(1).inh("BeginArrow", Some("11")));
    let drawing = DocBuilder::new().master(1, master).page(1, page).build();
    let mut session = crate::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session
        .edit("fixture", |doc| {
            *doc = drawing.clone();
            Ok(())
        })
        .unwrap();
    let undo = session.history().unwrap().undo_len();
    let _shared = crate::calc_index::SharedSteps::enter(3);
    let error = session.execute("sheet.set_cell", &json!({"master":1,"id":5,"cell":"BeginArrow","formula":"4"})).unwrap_err();
    assert!(error.to_string().contains("update inherited master values"), "{error}");
    assert_eq!(session.document(), Some(&drawing));
    assert_eq!(session.history().unwrap().undo_len(), undo);
    assert_eq!(crate::calc_index::shared_steps_left(), Some(0));
}

#[test]
fn a_number_alone_is_a_literal_with_its_sign_and_unit_and_nothing_else_is() {
    assert_eq!(literal("3"), Some((3.0, Unit::Unitless)));
    assert_eq!(literal("3 in"), Some((3.0, Unit::Inch)));
    assert_eq!(literal("-0.25 mm"), Some((-0.25, Unit::Millimetre)));
    assert_eq!(literal("+2"), Some((2.0, Unit::Unitless)));
    assert_eq!(literal("25%"), Some((25.0, Unit::Percent)));
    for not in ["1+2", "Width", "3 IN^2", "--3", "TRUE", "\"3\"", "8FT 4IN", "3 in * 2", "3%%", "-25%", "PI()"] {
        assert_eq!(literal(not), None, "{not}");
    }
}

#[test]
fn a_literal_fits_the_internal_unit_or_is_none() {
    assert_eq!(literal_in_unit(2.54, Unit::Centimetre), Some(1.0));
    assert_eq!(literal_in_unit(3.0, Unit::Unitless), Some(3.0));
    assert_eq!(literal_in_unit(25.0, Unit::Percent), Some(0.25));
    assert_eq!(literal_in_unit(f64::INFINITY, Unit::Inch), None);
    assert_eq!(literal_in_unit(f64::NAN, Unit::Inch), None);
    assert_eq!(literal_in_unit(1e308, Unit::Mile), None, "a number that does not fit is not finite");
}

#[test]
fn a_string_is_quoted_with_its_quotation_marks_doubled() {
    assert_eq!(quoted("Unit cost"), "\"Unit cost\"");
    assert_eq!(quoted("say \"hi\""), "\"say \"\"hi\"\"\"");
    assert_eq!(quoted(""), "\"\"");
}

#[test]
fn a_text_is_read_by_the_kind_of_cell_it_is_typed_in() {
    let mut nodes = MAX_CALL_NODES;
    assert!(matches!(read_text("  ", ValueKind::Scalar, &mut nodes), Ok(Typed::Clear)));
    assert!(matches!(read_text(" = ", ValueKind::Scalar, &mut nodes), Ok(Typed::Clear)));
    assert!(matches!(read_text("Unit cost", ValueKind::Text, &mut nodes), Ok(Typed::Text(t)) if t == "Unit cost"));
    assert!(matches!(read_text("=Prop.Cost", ValueKind::Text, &mut nodes), Ok(Typed::Formula(_))));
    assert!(matches!(read_text("\"x\"", ValueKind::Text, &mut nodes), Ok(Typed::Formula(_))), "a string literal is a formula as it stands");
    assert!(matches!(read_text("3 in", ValueKind::Length, &mut nodes), Ok(Typed::Literal { .. })));
    assert!(matches!(read_text("Width*2", ValueKind::Length, &mut nodes), Ok(Typed::Formula(_))));
    let e = read_text("1+", ValueKind::Scalar, &mut nodes).err().unwrap();
    assert!(e.bad_params && e.message.contains("unexpected_end") && e.message.contains("byte 2"), "{}", e.message);
    // The parts a call may hold are counted, and a text past them is refused in words.
    let mut few = 2_usize;
    let e = read_text("1+2+3+4", ValueKind::Scalar, &mut few).err().unwrap();
    assert!(e.message.contains("too many parts"), "{}", e.message);
}

#[test]
fn a_change_of_a_cell_moves_a_shape_when_it_is_the_pose_the_size_the_ends_or_the_outline() {
    assert!(moves_shape(&CellAddr::direct("PinX")));
    assert!(moves_shape(&CellAddr::in_row("Geometry", Some(0), RowKey::Ix(1), "X")));
    assert!(moves_shape(&CellAddr::in_row("Connection", None, RowKey::Ix(0), "X")));
    assert!(!moves_shape(&CellAddr::direct("FillForegnd")));
    assert!(!moves_shape(&CellAddr::in_row("Scratch", None, RowKey::Ix(0), "A")));
}
