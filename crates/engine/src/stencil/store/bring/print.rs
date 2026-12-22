
/// A fingerprint of a sheet, and what it cost to take, which is also what a comparison of two sheets that hash alike costs.
}

impl Print {
    /// The cost in the meter's units: a node is one, and 32 bytes of text are one (as the survey counts a formula's source).
