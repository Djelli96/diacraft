#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fault {
    Off,
    /// Every value written is `garbled`, which no parser of the reader's reads.
    Unreadable,
    /// Every attribute written is written again after it, under the same name.
    Repeated,
    /// The declaration of a prefix of the writer's own, made on a tag for a namespace the place does not bind, is written twice.
    DeclaredTwice,
}

}

/// The text to write in place of `text` under the fault now injected.
