use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use diacraft_calc::CellError::{DivZero, Na, Num, Value};
use diacraft_units::Unit::{AngleDefault, Degree, Radian};

use crate::{E, check_table, eval, mismatch};

fn deg(x: f64) -> f64 {
    x.to_radians()
}

#[test]
fn all_vectors() {
    check_table(&[
        ("ALL", "SIN(7/0)", E::Err(DivZero)),
        ("ALL", "ATAN2(NA(),1)", E::Err(Na)),
        ("ALL", "DEG(7/0)", E::Err(DivZero)),
        ("ALL", "SIN(30 deg)", E::N(0.5)),
        ("ALL", "SIN(30)", E::N(-0.9880316240928618)),
    ]);
    check_table(&[
        ("ACOS", "ACOS(0)", E::U(FRAC_PI_2, AngleDefault)),
        ("ACOS", "ACOS(-1)", E::U(PI, AngleDefault)),
        ("ACOS", "ACOS(0.5)", E::U(1.0471975511965976, AngleDefault)),
        ("ACOS", "ACOS(1.5)", E::Err(Value)),
        ("ACOS", "ACOS(-1.5)", E::Err(Value)),
        ("ACOS", "ACOS(1)", E::U(0.0, AngleDefault)),
        ("ASIN", "ASIN(1)", E::U(FRAC_PI_2, AngleDefault)),
        ("ASIN", "ASIN(-0.5)", E::U(-std::f64::consts::FRAC_PI_6, AngleDefault)),
        ("ASIN", "ASIN(2)", E::Err(Value)),
        ("ATAN", "ATAN(1)", E::U(FRAC_PI_4, AngleDefault)),
        ("ATAN", "ATAN(-1)", E::U(-FRAC_PI_4, AngleDefault)),
        ("ATAN", "ATAN(1E300)", E::U(FRAC_PI_2, AngleDefault)),
        ("ATAN2", "ATAN2(2,0)", E::U(FRAC_PI_2, AngleDefault)),
        ("ATAN2", "ATAN2(0,2)", E::U(0.0, AngleDefault)),
        ("ATAN2", "ATAN2(1,1)", E::U(FRAC_PI_4, AngleDefault)),
        ("ATAN2", "ATAN2(1,SQRT(3))", E::U(std::f64::consts::FRAC_PI_6, AngleDefault)),
        ("ATAN2", "ATAN2(-3,-3)", E::U(-2.356194490192345, AngleDefault)),
        ("ATAN2", "ATAN2(3,-3)", E::U(2.356194490192345, AngleDefault)),
        ("ATAN2", "ATAN2(0,0)", E::U(0.0, AngleDefault)),
        ("ATAN2", "ATAN2(0,-2)", E::U(PI, AngleDefault)),
        ("ATAN2", "ATAN2(1 ft,12 in)", E::U(FRAC_PI_4, AngleDefault)),
        ("ATAN2", "ATAN2(-1E-30,-2)", E::U(-PI, AngleDefault)),
        ("ATAN2", "ATAN2(1.25,2.25)", E::U(1.25f64.atan2(2.25), AngleDefault)),
        ("ATAN2", "ATAN2(-(3-3),-2)", E::U(PI, AngleDefault)),
    ]);
    check_table(&[
        ("ANG360", "ANG360(395 deg)", E::U(deg(35.0), Degree)),
        ("ANG360", "ANG360(-9.8 rad)", E::U(2.7663706143591725, Radian)),
        ("ANG360", "ANG360(-90 deg)", E::U(deg(270.0), Degree)),
        ("ANG360", "ANG360(45)", E::U(45.0 - 7.0 * TAU, AngleDefault)),
        ("ANG360", "ANG360(400 deg)", E::U(deg(40.0), Degree)),
        ("ANG360", "ANG360(1.5 rad)", E::U(1.5, Radian)),
        ("ANG360", "ANG360(1.5)", E::U(1.5, AngleDefault)),
        ("ANG360", "ANG360(-1E-20)", E::U(0.0, AngleDefault)),
        ("ANG360", "ANG360(360 deg)", E::U(0.0, Degree)),
        ("ANG360", "ANG360(\"goat\")", E::Err(Value)),
    ]);
}

#[test]
fn the_sine_family() {
    check_table(&[
        ("COS", "COS(45 deg)", E::N(deg(45.0).cos())),
        ("COS", "COS(60 deg)", E::N(0.5)),
        ("COS", "COS(1)", E::N(0.5403023058681398)),
        ("COS", "COS(0 deg)", E::N(1.0)),
        ("COSH", "COSH(45 deg)", E::N(deg(45.0).cosh())),
        ("COSH", "COSH(1)", E::N(1.5430806348152437)),
        ("COSH", "COSH(0)", E::N(1.0)),
        ("COSH", "COSH(-1)", E::N(1.5430806348152437)),
        ("COSH", "COSH(1000)", E::Err(Num)),
        ("SIN", "SIN(45 deg)", E::N(deg(45.0).sin())),
        ("SIN", "SIN(1)", E::N(0.8414709848078965)),
        ("SIN", "SIN(1 rad)", E::N(0.8414709848078965)),
        ("SINH", "SINH(45 deg)", E::N(deg(45.0).sinh())),
        ("SINH", "SINH(1)", E::N(1.1752011936438014)),
        ("SINH", "SINH(0)", E::N(0.0)),
        ("SINH", "SINH(-1)", E::N(-1.1752011936438014)),
        ("SINH", "SINH(1000)", E::Err(Num)),
        ("TAN", "TAN(45 deg)", E::N(1.0)),
        ("TAN", "TAN(1)", E::N(1.5574077246549023)),
        ("TANH", "TANH(-45 deg)", E::N((-deg(45.0)).tanh())),
        ("TANH", "TANH(-45)", E::N(-1.0)),
        ("TANH", "TANH(0)", E::N(0.0)),
        ("TANH", "TANH(1)", E::N(0.7615941559557649)),
    ]);
    check_table(&[
        ("DEG", "DEG(PI()/4)", E::U(FRAC_PI_4, Degree)),
        ("DEG", "DEG(30 deg)", E::U(deg(30.0), Degree)),
        ("DEG", "DEG(1.5 rad)", E::U(1.5, Degree)),
        ("DEG", "SIN(DEG(PI()/2))", E::N(1.0)),
        ("RAD", "RAD(45)", E::U(FRAC_PI_4, Radian)),
        ("RAD", "RAD(180)", E::U(PI, Radian)),
        ("RAD", "RAD(45 deg)", E::U(FRAC_PI_4, Radian)),
        ("RAD", "RAD(1.5 rad)", E::U(1.5, Radian)),
        ("RAD", "RAD(ATAN2(1,1))", E::U(FRAC_PI_4, Radian)),
    ]);
    let _ = mismatch;
}
