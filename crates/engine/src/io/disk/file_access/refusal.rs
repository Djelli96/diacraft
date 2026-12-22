
/// Why a path was refused. One word each, fixed: the path itself is never in them (see [`Refusal::words`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No root of this kind was given: nothing may be read, or nothing may be written.
    NotGranted(Access),
    /// The path leads, once resolved, outside every root of its kind.
    Outside(Access),
    /// The path is inside a root by its name and cannot be resolved: a link that leads nowhere, a loop of links, a missing folder under a `..` or a folder that may not be looked into.
    Unresolved(Access),
    Unusable,
    /// The file that was opened is not the file that was checked: something was put in the path's place meanwhile.
    Swapped(Access),
}

impl Refusal {
    /// The refusal in words for a person and for an agent, which begin `automation ` and hold no text of the path.
    pub fn words(self) -> &'static str {
        match self {
            Refusal::NotGranted(Access::Read) => {
                "automation filesystem access is not granted: no folder may be read (grant one with --automation-read-root)"
            }
            Refusal::NotGranted(Access::Write) => {
                "automation filesystem access is not granted: no folder may be written (grant one with --automation-write-root)"
            }
            Refusal::Outside(Access::Read) => {
                "automation path rejected: the file is outside the folders granted for reading (--automation-read-root)"
            }
            Refusal::Outside(Access::Write) => {
                "automation path rejected: the file is outside the folders granted for writing (--automation-write-root)"
            }
            Refusal::Unresolved(Access::Read) => {
                "automation path rejected: the path cannot be resolved to a place inside the folders granted for reading (a link that leads nowhere, a loop of links, a missing folder or no permission)"
            }
            Refusal::Unresolved(Access::Write) => {
                "automation path rejected: the path cannot be resolved to a place inside the folders granted for writing (a link that leads nowhere, a loop of links, a missing folder or no permission)"
            }
            Refusal::Unusable => "automation path rejected: the path is empty, too long, has too many parts or is not a name the system can use",
            Refusal::Swapped(Access::Read) => {
                "automation path rejected: the file that was opened is not the file that was checked (a link was put in its place meanwhile), so it was not read"
            }
            Refusal::Swapped(Access::Write) => {
                "automation path rejected: the file that was opened is not the file that was checked (a link was put in its place meanwhile), so it was not written"
            }
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.words())
    }
}

impl std::error::Error for Refusal {}
