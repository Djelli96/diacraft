#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteRoute {
    Paste,
    Duplicate,
    /// A move or copy to another page of the drawing (`shape.transfer_page`, `transfer.rs`): the shapes keep their places on paper rather than being arranged inside the page's lists, and a
    /// move takes the shapes' comments along (`move_comments`).
    Transfer {
        move_comments: bool,
    },
}

impl PasteRoute {
    /// Whether the copies come by a transfer to another page.
