
/// What a page was made ready for: the kind of query, and the shapes that move (sorted, each once; they are never targets).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Warm {
    pub moving: Vec<u32>,
    pub kind: Kind,
}

impl Warm {
    pub fn new(moving: &[u32], kind: Kind) -> Warm {
        let mut moving = moving.to_vec();
        moving.sort_unstable();
        moving.dedup();
        Warm { moving, kind }
    }
}

