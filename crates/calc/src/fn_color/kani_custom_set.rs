//! Kani proof of the number a custom colour set's cell holds ([`custom_scheme_value`]): which cell and which formula give 65535, and that no other does.

use diacraft_doc::{CellName, SectionKey};
use diacraft_formula::{BinaryOp, Call, Qualifier, Segment};

use super::*;

/// The cell's own address, a cell of another name, and one of its name in a section.
fn addresses() -> [CellAddr; 3] {
    [
        CellAddr::direct("ColorSchemeIndex"),
        CellAddr::direct("ThemeIndex"),
        CellAddr { section: Some(SectionKey::new("User", None)), row: None, cell: CellName::new("ColorSchemeIndex") },
    ]
}

/// A call of `name` with no arguments, with a sheet before it where `qualified`.
fn call(name: &str, qualified: bool) -> Expr {
    let qualifiers = if qualified { vec![Qualifier::Path(vec![Segment::new("a")])] } else { Vec::new() };
    Expr::Call(Box::new(Call { qualifiers, name: Arc::from(name), args: Vec::new() }))
}

/// [`custom_scheme_value`] for a call of **any** name of three ASCII characters: 65535, a plain number, exactly for a bare `USE` in any letter case in the
/// sheet's own `ColorSchemeIndex`; nothing for another name, for a call with a sheet before it, for another cell and for a section's cell of that name.
/// What the harness made is forgotten: the drop of a formula, which holds formulas, is unrolled at every level.
#[kani::proof]
#[kani::unwind(18)]
fn only_a_bare_use_call_in_the_colour_scheme_cell_holds_the_custom_sets_number() {
    let letters: [u8; 3] = kani::any();
    kani::assume(letters.is_ascii());
    let name = std::str::from_utf8(&letters).unwrap_or("");
    let addrs = addresses();
    let at: usize = kani::any();
    kani::assume(at < addrs.len());
    let qualified: bool = kani::any();
    let expr = if qualified { call(name, true) } else { call(name, false) };
    let value = custom_scheme_value(&addrs[at], &expr);
    let is_use = (letters[0] | 0x20 == b'u') & (letters[1] | 0x20 == b's') & (letters[2] | 0x20 == b'e');
    if is_use & !qualified & (at == 0) {
        assert!(matches!(&value, Some(Value::Number(q)) if (q.stored == 65535.0) & (q.unit == Unit::Unitless)));
    } else {
        assert!(value.is_none());
    }
    kani::cover!((letters == *b"USE") & value.is_some(), "USE");
    kani::cover!((letters == *b"use") & value.is_some(), "use");
    kani::cover!(is_use & qualified & (at == 0), "a sheet before the call");
    kani::cover!(is_use & !qualified & (at == 2), "a section's cell");
    std::mem::forget((addrs, expr, value));
}

/// A `USE` call inside a larger formula, `USE(...)+65281` as a page that takes a set holds it, is worked out as any formula.
#[kani::proof]
#[kani::unwind(18)]
fn a_use_call_inside_a_formula_is_worked_out() {
    let addr = CellAddr::direct("ColorSchemeIndex");
    let expr = Expr::Binary(BinaryOp::Add, Box::new(call("USE", false)), Box::new(Expr::Bool(true)));
    let value = custom_scheme_value(&addr, &expr);
    assert!(value.is_none());
    std::mem::forget((addr, expr, value));
}
