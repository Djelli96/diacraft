//! Every vector of the batch, as data.

use diacraft_calc::CellError::{self, DivZero, Na, Ref};
use diacraft_units::Unit::{Centimetre, Inch};
#[test]
fn all_vectors() {
    check_table(&[
        ("ALL", "NOT(-3)", E::B(false)),
        ("ALL", "NOT(0.25)", E::B(false)),
        ("ALL", "NOT(4E-12)", E::B(false)),
        ("ALL", "IF(4,5,7)", E::N(5.0)),
        ("ALL", "AND(2,3)", E::B(true)),
        ("ALL", "NOT(4 ft)", E::B(false)),
        ("ALL", "NOT(0 ft)", E::B(true)),
        ("ALL", "NOT(\"0\")", E::B(true)),
        ("ALL", "NOT(\"1=0\")", E::B(true)),
        ("ALL", "NOT(\"goat\")", E::B(true)),
        ("ALL", "IF(\"goat\",5,7)", E::N(7.0)),
        ("ALL", "NOT(\"\")", E::B(true)),
        ("ALL", "IF(4>2,5,7/0)", E::N(5.0)),
        ("ALL", "IFERROR(4,7/0)", E::N(4.0)),
        ("ALL", "IF(7/0,5,7)", E::Err(DivZero)),
        ("ALL", "ISERROR(7/0)", E::B(true)),
    ]);
    let rows = [
        ("ALL", "ISERROR(Scratch.A1)", E::B(true)),
        ("ALL", "Scratch.A1*5", E::N(10.0)),
        ("ALL", "ISERROR(Scratch.A1*2)", E::B(false)),
        ("ALL", "IFERROR(Scratch.A1*2,9)", E::N(4.0)),
        ("ALL", "ISERROR(Scratch.B1)", E::B(false)),
        ("IFERROR", "IFERROR(Scratch.A1,9)", E::N(9.0)),
        ("operators", "Scratch.A1*5", E::N(10.0)),
        ("cells", "GUARD(Scratch.A1)", E::N(2.0)),
        ("cells", "DEPENDSON(Scratch.A3)", E::Err(Ref)),
    ];
    check_table(&[
        ("AND", "AND(3>2,1>2,4>2)", E::B(false)),
        ("AND", "AND(5)", E::B(true)),
        ("AND", "AND(0)", E::B(false)),
        ("AND", "AND(1>2,7/0)", E::Err(DivZero)),
        ("AND", "AND(7/0,1>2)", E::Err(DivZero)),
        ("AND", "AND(NA(),2>1)", E::Err(Na)),
        ("OR", "OR(4<2,3>2)", E::B(true)),
        ("OR", "OR(7)", E::B(true)),
        ("OR", "OR(0)", E::B(false)),
        ("OR", "OR(4>2,7/0)", E::Err(DivZero)),
        ("OR", "OR(7/0,4>2)", E::Err(DivZero)),
        ("OR", "OR(4<2,,3<2)", E::B(false)),
        ("OR", "OR(4<2,3>2,)", E::B(true)),
        ("NOT", "NOT(4>2)", E::B(false)),
        ("NOT", "NOT(0)", E::B(true)),
        ("NOT", "NOT(NA())", E::Err(Na)),
        ("NOT", "NOT(0)*7", E::N(7.0)),
        ("AND", "AND(4>2,,3>2)", E::B(true)),
    ]);
    check_table(&[
        ("IF", "IF(4>2,5,7/0)", E::N(5.0)),
        ("IF", "IF(4<2,REF(),7)", E::N(7.0)),
        ("IF", "IF(4>2,NA(),7)", E::Err(Na)),
        ("IF", "IF(7/0,5,7)", E::Err(DivZero)),
        ("IF", "IF(NA(),5,5)", E::Err(Na)),
        ("IF", "IF(4>2,3 cm,2 in)", E::U(3.0 / 2.54, Centimetre)),
        ("IF", "IF(4<2,3 cm,2 in)", E::U(2.0, Inch)),
        ("IF", "IF(4>2,\"yes\",7)", E::T("yes")),
        ("IF", "IF(4>2,,7)", E::B(true)),
        ("IF", "IF(4<2,5,)", E::B(false)),
        ("IF", "IF(\"1=0\",5,7)", E::N(7.0)),
        ("ALL", "IF(4>2)", E::Err(CellError::Value)),
        ("ALL", "IF(4>2,5)", E::Err(CellError::Value)),
        ("ALL", "IF(4>2,5,7,9)", E::Err(CellError::Value)),
        ("ALL", "NOT()", E::Err(CellError::Value)),
        ("ALL", "AND()", E::Err(CellError::Value)),
        ("ALL", "IFERROR(4)", E::Err(CellError::Value)),
        ("ALL", "NA(1)", E::Err(CellError::Value)),
        ("ALL", "REF(1)", E::Err(CellError::Value)),
    ]);
    check_table(&[
        ("IFERROR", "IFERROR(7/0,5)", E::N(5.0)),
        ("IFERROR", "IFERROR(NA(),5)", E::N(5.0)),
        ("IFERROR", "IFERROR(SQRT(-4),5)", E::N(5.0)),
        ("IFERROR", "IFERROR(4,7/0)", E::N(4.0)),
        ("IFERROR", "IFERROR(3 in,0)", E::U(3.0, Inch)),
        ("IFERROR", "IFERROR(NA(),7/0)", E::Err(DivZero)),
        ("IFERROR", "IFERROR(NOT(7/0),FALSE)", E::B(false)),
        ("IFERROR", "IFERROR(NOT(7/0),TRUE)", E::B(true)),
        ("IFERROR", "IFERROR(7/0,)", E::B(false)),
    ]);
}

#[test]
fn the_error_tests() {
    check_table(&[
        ("ISERR", "ISERR(NA())", E::B(false)),
        ("ISERR", "ISERR(7/0)", E::B(true)),
        ("ISERR", "ISERR(REF())", E::B(true)),
        ("ISERR", "ISERR(SQRT(-4))", E::B(true)),
        ("ISERR", "ISERR(9)", E::B(false)),
        ("ISERR", "1+ISERR(7/0)", E::N(2.0)),
        ("ISERRNA", "ISERRNA(NA())", E::B(true)),
        ("ISERRNA", "ISERRNA(9)", E::B(false)),
        ("ISERRNA", "ISERRNA(7/0)", E::B(false)),
        ("ISERRNA", "ISERRNA(REF())", E::B(false)),
        ("ISERROR", "ISERROR(NA())", E::B(true)),
        ("ISERROR", "ISERROR(7/0)", E::B(true)),
        ("ISERROR", "ISERROR(REF())", E::B(true)),
        ("ISERROR", "ISERROR(SQRT(-4))", E::B(true)),
        ("ISERROR", "ISERROR(9)", E::B(false)),
        ("ISERROR", "ISERROR(\"goat\")", E::B(false)),
        ("ISERROR", "ISERROR(FALSE)", E::B(false)),
        ("ISERROR", "ISERROR(\"\")", E::B(false)),
        ("ISERROR", "NOT(ISERROR(NA()))", E::B(false)),
        ("ISERRVALUE", "ISERRVALUE(4+\"goat\")", E::B(true)),
        ("ISERRVALUE", "ISERRVALUE(7/0)", E::B(false)),
        ("ISERRVALUE", "ISERRVALUE(NA())", E::B(false)),
        ("ISERRVALUE", "ISERRVALUE(REF())", E::B(false)),
        ("ISERRVALUE", "ISERRVALUE(9)", E::B(false)),
        ("ISERRVALUE", "ISERRVALUE(\"goat\")", E::B(false)),
    ]);
    let rows: [(&str, bool, bool, bool, bool); 6] = [
        ("7/0", true, true, false, false),
        ("4+\"goat\"", true, true, false, true),
        ("REF()", true, true, false, false),
        ("SQRT(-4)", true, true, false, false),
        ("NA()", true, false, true, false),
        ("POW(2 in,1.5)", true, true, false, false),
    ];
    check_table(&[
        ("NA", "NA()", E::Err(Na)),
        ("NA", "ISERRNA(NA())", E::B(true)),
        ("NA", "NA()+1", E::Err(Na)),
        ("NA", "MAX(NA(),3)", E::Err(Na)),
        ("REF", "REF()", E::Err(Ref)),
        ("REF", "ISERROR(REF())", E::B(true)),
        ("REF", "REF()*7", E::Err(Ref)),
        ("REF", "REF()=4", E::Err(Ref)),
    ]);
    check_table(&[
        ("ALL", "Prop.Nothing", E::Err(Ref)),
        ("ALL", "ISERROR(Prop.Nothing)", E::B(true)),
        ("ALL", "IFERROR(Prop.Nothing,3)", E::N(3.0)),
        ("ALL", "Scratch.C7", E::Err(Ref)),
    ]);
    check_table(&[
        ("ALL", r#"NOT(")(")"#, E::B(true)),
        ("ALL", r#"NOT("1 +")"#, E::B(true)),
        ("ALL", r#"AND(TRUE,")(")"#, E::B(false)),
        ("ALL", r#"OR(FALSE,")(")"#, E::B(false)),
    ]);
}
