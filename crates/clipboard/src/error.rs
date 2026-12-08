//! Why a clipboard operation did not happen.

use thiserror::Error;

/// Why a clipboard operation did not happen.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ClipboardError {
    /// There is no system clipboard to reach: no display, no server, or a compositor without the protocol.
    #[error("there is no system clipboard: {0}")]
    Unavailable(String),
    /// An earlier operation has not answered yet.
    #[error("the system clipboard has not answered an earlier request")]
    Busy,
    /// The system, or the program that owns the clipboard, did not answer in time.
    #[error("the system clipboard did not answer in time")]
    Timeout,
    /// The data is larger than what is allowed.
    #[error("the clipboard data is larger than {limit} bytes")]
    TooLarge { limit: usize },
    /// This system cannot do what was asked.
    #[error("not supported by this clipboard: {0}")]
    Unsupported(String),
    /// A text format that is not UTF-8.
    #[error("the clipboard text is not UTF-8")]
    NotText,
    /// A promised format could not be made.
    #[error("a promised clipboard format could not be made: {0}")]
    Render(String),
    /// The system refused, or the protocol went wrong.
    #[error("the system clipboard failed: {0}")]
    Failed(String),
    /// The clipboard service has stopped.
    #[error("the clipboard service has stopped")]
    Closed,
}
