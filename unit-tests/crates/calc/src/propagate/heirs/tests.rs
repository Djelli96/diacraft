use super::*;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};

#[test]
fn style_index_growth_requires_steps_and_bytes() {
    let doc = DocBuilder::new()
        .style(1, StyleBuilder::new().links(Some(0), Some(0), Some(0)))
        .style(2, StyleBuilder::new().links(Some(1), None, None))
        .build();
    for budget in [Budget::with_steps(0), Budget { steps: 10, bytes: 0 }, Budget::with_steps(1), Budget { steps: 10, bytes: KEY_BYTES }] {
        let mut ctx = EvalCtx::new(EvalOptions::default(), budget);
        let heirs = Heirs::walk(&mut Evaluator::new(&doc, &mut ctx), false);
        assert!(ctx.stats.budget_exhausted);
        assert!(heirs.based_on.is_empty(), "indexed parent links on a spent budget: {:?}", heirs.based_on);
        assert!(heirs.by_link.is_empty());
    }
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    let heirs = Heirs::walk(&mut Evaluator::new(&doc, &mut ctx), false);
    assert!(heirs.based_on.get(&0).is_some_and(|children| children.contains(&1)));
    assert_eq!(heirs.based_on.get(&1).map(Vec::as_slice), Some([2].as_slice()));
    assert!(!ctx.stats.budget_exhausted);
}

#[test]
fn master_cells_share_the_indexed_instances_after_the_walk() {
    let master = MasterBuilder::new().shape(ShapeBuilder::new(3));
    let page = PageBuilder::new().shape(ShapeBuilder::new(4).master(1)).shape(ShapeBuilder::new(5).master(1));
    let doc = DocBuilder::new().master(1, master).page(1, page).build();
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::with_steps(12));
    let mut ev = Evaluator::new(&doc, &mut ctx);
    let mut heirs = Heirs::walk(&mut ev, true);
    let source = SheetRef::Shape(ShapeRef::top(Owner::Master(1), 0));
    let first = heirs.of(&mut ev, &source);
    assert_eq!(first.len(), 2);
    assert!(!ev.ctx.take_steps(13));
    let next = heirs.of(&mut ev, &source);
    assert!(Rc::ptr_eq(&first, &next), "another changed cell copied the same master's instances");
}
