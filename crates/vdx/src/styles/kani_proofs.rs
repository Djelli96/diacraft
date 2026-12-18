//! The links between styles: three styles and the root, each linked once to any place, in order, as a file's styles are.

use super::{end_of, link};

const PLACES: usize = 4;

/// Whether the chain from `from` along the links kept so far comes to `to`, walked a step at a time.
fn reaches(kept: &[usize; PLACES], from: usize, to: usize) -> bool {
    let mut at = from;
    for _ in 0..PLACES {
        if at == to {
            return true;
        }
        at = kept[at];
    }
    false
}

/// A link is refused exactly when its target already leads back to it, so the refused one is the link that would close the circle; and with every link
/// made, each chain ends.
#[kani::proof]
#[kani::unwind(6)]
fn a_link_is_refused_exactly_when_it_closes_a_circle() {
    let links: [usize; PLACES] = kani::any();
    kani::assume(links[1] < PLACES && links[2] < PLACES && links[3] < PLACES);
    let mut up: [usize; PLACES] = [0, 1, 2, 3];
    // The links that were made. A place with none names itself.
    let mut kept = up;
    let mut refused = 0;
    for from in 1..PLACES {
        let closes = reaches(&kept, links[from], from);
        let made = link(&mut up, from, links[from]);
        assert!(made != closes);
        if made {
            kept[from] = links[from];
        } else {
            refused += 1;
        }
    }
    for from in 0..PLACES {
        let end = end_of(&mut up, from);
        assert!(kept[end] == end && reaches(&kept, from, end));
    }
    kani::cover!(refused == 0, "every link made");
    kani::cover!(refused == 3, "three styles that each name themselves");
    kani::cover!((refused == 1) & (links[1] == 2) & (links[2] == 3) & (links[3] == 1), "a circle of three");
}
