//! Kani harnesses for the margin a container has ([`chosen_margin`]), read from a cell a file gives.

use super::*;

/// [`chosen_margin`], for **every** held number (or none) and every default: a finite number not below 0; the number used (the held one, else the default) when it is
/// finite and not below 0; 0 for one below 0 and for one that is no finite number.
#[kani::proof]
fn a_containers_margin_is_finite_and_never_below_zero() {
    let (held, default): (f64, f64) = (kani::any(), kani::any());
    let holds: bool = kani::any();
    let given = if holds { Some(held) } else { None };
    let used = if holds { held } else { default };
    let got = chosen_margin(given, default);
    assert!(got.is_finite() && got >= 0.0);
    if used.is_finite() && used >= 0.0 {
        assert!(got == used);
    } else {
        assert!(got == 0.0);
    }
    kani::cover!(holds & (got == held) & (held > 0.0) & (default < 0.0), "the held margin wins over the default");
    kani::cover!(!holds & (got == default) & (default > 0.0), "the default margin");
    kani::cover!(holds & held.is_infinite() & (got == 0.0), "an infinite margin is 0");
}
