//! **A pattern's default under a theme**: on a shape that selects a theme `THEMEVAL("FillPattern",d)` and
//! `THEMEVAL("LinePattern",d)` give `d`, as the drawings of the reference application store them. Every other name, and these two without a `default`,
//! follow the theme.

use diacraft_calc::{Budget, EvalCtx, EvalOptions, Evaluator, Value};
use diacraft_testkit::build::ShapeBuilder;
use diacraft_testkit::theme::ThemeXml;

use crate::{E, mismatch, probe};

/// The shape selects the composed theme (every scheme cell 40) and asks for entry 2 of its fill, line and effect lists, which give fill pattern 1 and
/// line pattern 9.
fn themed(sb: ShapeBuilder) -> ShapeBuilder {
    ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"]
        .iter()
        .fold(sb, |sb, name| sb.cell(name, "40"))
        .cell("QuickStyleFillColor", "2")
        .cell("QuickStyleFillMatrix", "2")
        .cell("QuickStyleLineColor", "2")
        .cell("QuickStyleLineMatrix", "2")
        .cell("QuickStyleEffectsMatrix", "2")
}

fn value_of(formula: &str) -> Value {
    let (mut doc, at) = probe(themed, formula);
    doc.themes.push(ThemeXml::default().part());
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    Evaluator::new(&doc, &mut ctx).evaluate(&at)
}

#[track_caller]
fn check(formula: &str, want: E) {
    if let Some(why) = mismatch(&value_of(formula), &want) {
        panic!("{formula}: {why}");
    }
}

#[test]
fn a_fill_or_line_pattern_named_with_a_default_gives_the_default_under_a_theme() {
    for (formula, want) in [
        (r#"THEMEVAL("FillPattern",0)"#, 0.0),
        (r#"THEMEVAL("FillPattern",9)"#, 9.0),
        (r#"THEMEVAL("fillpattern",28)"#, 28.0),
        (r#"THEMEVAL("LinePattern",10)"#, 10.0),
        (r#"THEMEVAL("LINEPATTERN",0)"#, 0.0),
    ] {
        check(formula, E::N(want));
    }
}

#[test]
fn the_same_two_names_without_a_default_and_every_other_name_follow_the_theme() {
    // The theme's entry 2 gives fill pattern 1 and line pattern 9, a line of 1 point, a round cap, rounding 0.125 in and a shadow.
    check(r#"THEMEVAL("FillPattern")"#, E::Any(1.0));
    check(r#"THEMEVAL("LinePattern")"#, E::Any(9.0));
    // `ConnectorPattern` is another name of the same property and keeps its theme answer.
    check(r#"THEMEVAL("ConnectorPattern",10)"#, E::Any(9.0));
    check(r#"THEMEVAL("LineWeight",0.5)"#, E::Any(12700.0 / 914_400.0));
    check(r#"THEMEVAL("LineCap",2)"#, E::Any(0.0));
    check(r#"THEMEVAL("LineRounding",0.5)"#, E::Any(0.125));
    check(r#"THEMEVAL("ShadowPattern",0)"#, E::Any(1.0));
    check(r#"THEMEVAL("FillColor",RGB(1,2,3))"#, E::Col(0x1b, 0x37, 0x54));
}
