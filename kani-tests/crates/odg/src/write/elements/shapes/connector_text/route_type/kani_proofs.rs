//! Kani proof of the kind of route a connector is drawn in ([`drawn_kind`], of `docs/commands/connectors.md`).

use super::drawn_kind;

/// [`drawn_kind`] for **every** two numbers, NaN and the infinities too, each there or not: a connector with no cell of its own has no kind; its own number is the kind unless it is 0 (`-0` is 0), then the
/// page's unless that is 0 or not there, and then 1. **So the kind is never 0**, which would say nothing.
#[kani::proof]
fn a_connectors_kind_is_its_own_then_its_pages_then_right_angles_and_never_nothing() {
    let (own, page): (Option<f64>, Option<f64>) = (kani::any(), kani::any());
    let got = drawn_kind(own, page);
    assert!(got.is_some() == own.is_some());
    let says = |kind: Option<f64>| kind.is_some_and(|kind| kind != 0.0);
    if let Some(kind) = got {
        assert!(kind != 0.0);
        let bits = Some(kind.to_bits());
        if says(own) {
            assert!(bits == own.map(f64::to_bits));
        } else if says(page) {
            assert!(bits == page.map(f64::to_bits));
        } else {
            assert!(kind == 1.0);
        }
    }
    kani::cover!((own == Some(2.0)) & (page == Some(16.0)) & (got == Some(2.0)), "a connector with a kind of its own");
    kani::cover!((own == Some(0.0)) & (page == Some(16.0)) & (got == Some(16.0)), "a connector that follows its page");
    kani::cover!((own == Some(0.0)) & page.is_none() & (got == Some(1.0)), "neither says a kind");
    kani::cover!(own.is_none() & (page == Some(2.0)), "a shape that is no connector");
}
