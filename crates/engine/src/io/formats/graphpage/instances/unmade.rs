
/// Why no drawing was made of a file that was read: the memory, or a master its shapes come from.
#[derive(Debug)]
pub(crate) enum Unmade {
    NoMemory,
    Master(Problem),
}

impl From<NoMemory> for Unmade {
    fn from(_: NoMemory) -> Unmade {
        Unmade::NoMemory
    }
}
