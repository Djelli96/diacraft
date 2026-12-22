//! The tick of a field in the Data Graphic Fields pane, `Tick::of`.
use super::Tick;

/// `Tick::of` for **every** pair of counts: off exactly when no shape has an item, on exactly when some have one and they are at least all the shapes asked about,
/// and mixed exactly when some but fewer than those have one. A count of 0 shapes asked about with none that has an item is off.
#[kani::proof]
fn a_tick_is_off_for_none_on_for_all_and_mixed_for_some() {
    let with: usize = kani::any();
    let of: usize = kani::any();
    let tick = Tick::of(with, of);
    assert_eq!(tick == Tick::Off, with == 0);
    assert_eq!(tick == Tick::On, with > 0 && with >= of);
    assert_eq!(tick == Tick::Mixed, with > 0 && with < of);
    kani::cover!(tick == Tick::Off, "none");
    kani::cover!(tick == Tick::Mixed, "some");
    kani::cover!(tick == Tick::On, "all");
    kani::cover!((with == 0) & (of == 0), "no shapes at all");
    kani::cover!((with > of) & (of > 0), "more with an item than were asked about");
}
