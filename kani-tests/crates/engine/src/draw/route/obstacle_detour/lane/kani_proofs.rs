//! How an end joins the lane a layout kept for its connector.
//!
//! **Not proved here:** the choice of the lane's lines (`fewest`, `each_as_far_as_clear`: queries of the obstacles) and the test of the way that results. Their tests hold them.

use super::*;

fn any_dir() -> Dir {
    match kani::any::<u8>() % 4 {
        0 => Dir::Right,
        1 => Dir::Up,
        2 => Dir::Left,
        _ => Dir::Down,
    }
}

/// `join` for an end at the origin, any way or none, a lane's end of any finite place, and a flow either way: the corner it gives is on a line through the end, level or upright, and on a
/// line through the lane's end, so the legs to it and from it are square; an end with a way gives one only ahead of it.
#[kani::proof]
fn an_end_joins_its_lane_by_one_square_corner_ahead_of_it() {
    let lane: P = (kani::any(), kani::any());
    kani::assume(lane.0.is_finite() && lane.1.is_finite());
    let at: P = (0.0, 0.0);
    let dir = if kani::any() { Some(any_dir()) } else { None };
    let flow = Flow { is_level: kani::any() };
    let Some(corner) = join(at, dir, lane, flow) else { return };
    assert!(corner.0 == at.0 || corner.1 == at.1);
    assert!(corner.0 == lane.0 || corner.1 == lane.1);
    let Some(dir) = dir else { return };
    let ahead = flow.turned(dir.vector());
    if ahead.0 > 0.0 {
        assert!(corner.0 > at.0);
    } else if ahead.0 < 0.0 {
        assert!(corner.0 < at.0);
    } else if ahead.1 > 0.0 {
        assert!(corner.1 > at.1);
    } else {
        assert!(corner.1 < at.1);
    }
}
