/// A layer of the model's pages that the file's markup declares nowhere: the splice adds it to the document's layer set ("Pages, layers,
/// package": "a new layer appends a `draw:layer`"), with `draw:display` from `Visible` and `Print` and `draw:protected` from `Lock`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NewLayer {
    pub name: String,
    pub visible: bool,
    pub print: bool,
    pub protected: bool,
}

impl NewLayer {
    /// The `draw:display` word of the layer, `None` for `always`, the default, which is not written.
    pub(crate) fn display(&self) -> Option<&'static str> {
        match (self.visible, self.print) {
            (true, true) => None,
            (true, false) => Some("screen"),
            (false, true) => Some("printer"),
            (false, false) => Some("none"),
        }
    }
}

