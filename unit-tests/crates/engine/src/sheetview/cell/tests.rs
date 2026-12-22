use super::*;

#[test]
fn a_formula_that_calls_a_function_the_evaluator_does_not_have_is_found() {
    let parse = |t: &str| diacraft_formula::parse(t);
    assert!(!calls_unknown_function(&parse("IF(Width>1, GUARD(2), MAX(1,2))")));
    assert!(calls_unknown_function(&parse("1+FOOBAR(2)")));
    assert!(calls_unknown_function(&parse("IF(1, 2, nosuchthing(3))")), "in any letter case, nested");
    assert!(!calls_unknown_function(&parse("1 +* 2")), "a formula that does not parse is not a call of anything");
    assert!(!calls_unknown_function(&parse("Width*2")));
}

/// A shape of a document with `n` cells `User.R<i>` that each hold `2+3` and no value.
fn doc_with_unsaved(n: u32) -> (Document, SheetRef) {
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let mut shape = ShapeBuilder::new(1);
    for i in 0..n {
        shape = shape.set(CellAddr::in_row("User", None, RowKey::name(&format!("R{i}")), "Value"), diacraft_doc::Cell::with_formula("2+3", None));
    }
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    (doc, SheetRef::Shape(diacraft_doc::ShapeRef::top(diacraft_doc::Owner::Page(1), 0)))
}

fn shown(ctx: &Ctx<'_, '_>, i: u32) -> String {
    let addr = CellAddr::in_row("User", None, RowKey::name(&format!("R{i}")), "Value");
    view(ctx, &addr, "Value", None, None, &mut Counts::default()).unwrap().shown
}

#[test]
fn the_steps_of_a_read_run_out_and_the_cells_past_them_show_as_they_did_before() {
    // Counted: what one cell costs is measured, and a read with the steps for two and a half shows the first two worked out and the rest with the default of their kind.
    let (doc, sheet) = doc_with_unsaved(6);
    let res = Resolver::new(&doc);
    let one = {
        let mut eval = read_eval_ctx();
        let ctx = Ctx::new(&res, &sheet, &mut eval);
        assert_eq!(shown(&ctx, 0), "5");
        drop(ctx);
        READ_UNSAVED_STEPS - eval.steps_left()
    };
    assert!(one > 0);
    let mut eval = EvalCtx::new(EvalOptions::default(), Budget::with_steps(one * 2 + one / 2));
    let ctx = Ctx::new(&res, &sheet, &mut eval);
    let shown: Vec<String> = (0..6).map(|i| shown(&ctx, i)).collect();
    assert_eq!(shown[..2], ["5", "5"], "{shown:?}");
    assert!(shown[2..].iter().all(|s| s == "0"), "past the steps, the default: {shown:?}");
}
