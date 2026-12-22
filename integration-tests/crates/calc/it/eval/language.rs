//! The vectors that need an evaluator (literals, ranks, units, conversions, errors), as data.

    let v = eval("3 FT^2");
    let encoded = diacraft_calc::encode(&v).unwrap();
    assert_eq!(encoded.u.as_deref(), Some("MULTIDIM"), "U MULTIDIM");
    assert_eq!(encoded.v, "3FT^2", "V holds the number, the unit and the power");
}

#[test]
fn errors() {
}

#[test]
fn a_string_with_a_unit_reads_as_that_value() {
    // R44 `vDouble`: "A string may be a number or a number joined to a unit, and then the string's unit applies."
    let v = eval("ABS(\"3 in\")");
    assert_eq!(mismatch(&v, &E::U(3.0, Inch)), None, "{v:?}");
}

#[test]
fn a_formula_that_is_not_a_literal_takes_a_leading_equals_sign_off_in_the_parser_not_here() {
    // Typed `=1+2` and file text `1+2` are one parse; the evaluator sees the same tree.
    let a = eval("=1+2");
    let b = eval("1+2");
    assert_eq!(a, b);
}

#[test]
fn an_unknown_function_is_unsupported_and_a_declared_one_is_too() {
    // No value, so the saved one stands. The `FunctionDef` names are not in the model yet, so they are unknown names here too.
    let v = eval("NOT_A_REAL_NAME1(1,2)");
    assert_eq!(mismatch(&v, &E::Unsupported), None);
    let v = eval("_SHAPEMIN(1)");
    assert_eq!(mismatch(&v, &E::Unsupported), None);
    let v = eval("TODAY()");
    assert_eq!(mismatch(&v, &E::Unsupported), None, "date-time: TODAY is an unknown name");
}

#[test]
fn function_names_match_in_any_case() {
    for f in ["abs(-1)", "ABS(-1)", "Abs(-1)"] {
        let v = eval(f);
        assert_eq!(mismatch(&v, &E::N(1.0)), None, "{f}");
    }
}

#[test]
fn unsupported_poisons_what_is_built_on_it() {
    let v = eval("1+FOO(2)");
    assert_eq!(mismatch(&v, &E::Unsupported), None);
    // But a branch that is not taken is never looked at.
    let v = eval("IF(1,5,FOO(2))");
    assert_eq!(mismatch(&v, &E::N(5.0)), None);
}
