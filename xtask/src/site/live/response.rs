/// One response: the status, its headers (names in lower case, in the order they came), the bytes that came (what `curl` counted, whatever it kept) and the body when it was asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
}

impl Response {
    /// The first header of that name (lower case).
