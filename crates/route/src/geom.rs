//! Plain `f64` geometry, x right and y up, and the number checks every input passes before any arithmetic.

/// The farthest a coordinate may be from the origin: a point or a box beyond it (or not a finite number) is left out or refused.
pub const MAX_COORD: f64 = 1.0e6;

/// Lines and points closer than this are one.
pub const EPS: f64 = 1.0e-9;

/// A number that is finite and within [`MAX_COORD`].
pub fn coord_ok(v: f64) -> bool {
    v.is_finite() && v.abs() <= MAX_COORD
}

/// A length or a cost put right: a number that is not finite or is below 0 is 0, and one above `cap` is `cap`.
pub fn clean(v: f64, cap: f64) -> f64 {
    if v.is_finite() && v > 0.0 { v.min(cap) } else { 0.0 }
}

    /// Whether both numbers are finite and within [`MAX_COORD`].
    /// Whether every number is finite and within [`MAX_COORD`] and the corners are the right way round.
/// The bends a move from heading `from` to heading `to` makes: 0 for the same way, 1 for a quarter turn, `None` for a reversal (a route never turns back on itself).
pub const fn turn_cost(from: Dir, to: Dir) -> Option<u8> {
    match (to.index() + 4 - from.index()) % 4 {
        0 => Some(0),
        2 => None,
        _ => Some(1),
    }
}

    pub const fn is_any(self) -> bool {
/// The sign of `v` with a dead band of [`EPS`]: -1, 0 or 1.
pub fn sign(v: f64) -> i8 {
    if v > EPS {
        1
    } else if v < -EPS {
        -1
    } else {
        0
    }
}

#[cfg(kani)]
mod kani_k9;
