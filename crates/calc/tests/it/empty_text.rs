//! count as no value at all." Catalogued the `User` and `Property` rows, an empty `Prompt` is the empty string where it was
use diacraft_calc::CellError::Value;
    check_table_on(
        zed,
        &[
            // The two cells of the sample file: the cached value is 2 either way the empty cell is read.
            ("ALL", "MAX(2,User.Zed.Prompt)", E::N(2.0)),
            ("ALL", "ROUND(MAX(User.Zed.Prompt,1.5),0)", E::N(2.0)),
            // 0 and "no value" part ways below the other operand: 0 is the larger of -2 and nothing.
            ("ALL", "MAX(-2,User.Zed.Prompt)", E::N(0.0)),
            ("ALL", "MAX(User.Zed.Prompt,-2,-7)", E::N(0.0)),
            // The control of the vector: the number cell beside it.
            ("ALL", "MAX(2,User.Zed)", E::N(2.0)),
            // The empty string typed in the formula is the same empty value.
            ("ALL", "MAX(2,\"\")", E::N(2.0)),
        ],
    );
}

#[test]
fn min_takes_an_empty_text_cell_as_0() {
    check_table_on(
        zed,
        &[
            ("ALL", "MIN(5,User.Zed.Prompt)", E::N(0.0)),
            ("ALL", "MIN(User.Zed.Prompt,3,9)", E::N(0.0)),
            ("ALL", "MIN(User.Zed.Prompt,-3)", E::N(-3.0)),
            ("ALL", "MIN(-3,User.Zed.Prompt)", E::N(-3.0)),
            ("ALL", "MIN(\"\",4)", E::N(0.0)),
        ],
    );
    check_table_on(
        zed,
        &[
            ("ALL", "SUM(2,User.Zed.Prompt,3)", E::N(5.0)),
            ("ALL", "ABS(User.Zed.Prompt)", E::N(0.0)),
            ("ALL", "SQRT(User.Zed.Prompt)", E::N(0.0)),
            ("ALL", "INT(User.Zed.Prompt)", E::N(0.0)),
            ("ALL", "SIGN(User.Zed.Prompt)", E::N(0.0)),
            ("ALL", "COS(User.Zed.Prompt)", E::N(1.0)),
            ("ALL", "ROUND(User.Zed.Prompt,2)", E::N(0.0)),
            ("ALL", "TRUNC(2.7,User.Zed.Prompt)", E::N(2.0)),
            ("ALL", "POW(User.Zed.Prompt,2)", E::N(0.0)),
            ("ALL", "POW(5,User.Zed.Prompt)", E::N(1.0)),
            ("ALL", "BITOR(User.Zed.Prompt,6)", E::N(6.0)),
        ],
    );
        &[
            ("ALL", "MAX(2,User.Word.Prompt)", E::Err(Value)),
            ("ALL", "MAX(2,\"goat\")", E::Err(Value)),
            ("ALL", "MAX(2,User.Blank.Prompt)", E::Err(Value)),
            ("ALL", "MAX(2,\" \")", E::Err(Value)),
            ("ALL", "ABS(User.Word.Prompt)", E::Err(Value)),
        ],
    check_table_on(
        zed,
        &[
            ("ALL", "4+User.Zed.Prompt", E::Err(Value)),
            ("ALL", "4-User.Zed.Prompt", E::Err(Value)),
            ("ALL", "4*User.Zed.Prompt", E::Err(Value)),
            ("ALL", "4/User.Zed.Prompt", E::Err(Value)),
            ("ALL", "4+\"\"", E::Err(Value)),
            ("UMINUS", "-User.Zed.Prompt", E::Err(Value)),
            ("UMINUS", "+User.Zed.Prompt", E::Err(Value)),
            ("PCT", "User.Zed.Prompt%", E::Err(Value)),
            ("ALL", "User.Zed.Prompt^2", E::Err(Value)),
        ],
    );
