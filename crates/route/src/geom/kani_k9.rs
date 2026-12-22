//! Kani proofs of group K9 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The four ways and what the search reads off them, for **every** way, every index and every number: [`Dir::index`] and [`Dir::from_index`] are inverse;
//! [`Dir::opposite`] is the way two quarters round; [`turn_cost`] is 0 straight on, 1 for a quarter turn and never a reversal; a [`DirSet`] of one way is that
//! way alone; and [`sign`], which is all the search's `forced_bends` reads of its two numbers, is odd and three-valued with its dead band.

use super::{DIRS, Dir, DirSet, EPS, sign, turn_cost};

fn any_dir() -> Dir {
    let i: usize = kani::any();
    kani::assume(i < 4);
    DIRS[i]
}
