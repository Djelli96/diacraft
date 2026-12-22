#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaltPolicy {
    /// The seed of the choice: fixed, so a second run salts the same cells.
    pub seed: u64,
    /// One cell in this many is salted besides the first of each kind (at least 1).
    pub one_in: u64,
}

impl SaltPolicy {
    /// The salt of every scored run: one cell in a thousand, from a fixed seed.
    pub const STANDARD: SaltPolicy = SaltPolicy { seed: 0x5A17_0DD5_EED5_A17E, one_in: 1_000 };

    /// Whether the candidate numbered `index` (counting every candidate of the file from 0) is one of the sample.
