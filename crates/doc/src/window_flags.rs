//! The window settings a drawing holds: whether its drawing window shows the rulers, the grid, the guides and the connection points, and
//! the page breaks.
//!
//! They are the flags of a `Window` in the VSDX windows part (`windows.xml`; they are the window's and not a page's),
//! which the model keeps whole as a tree in [`crate::VsdxHeld::windows`]. A `Window` holds `ShowRulers`, `ShowGrid`, `ShowPageBreaks`, `ShowGuides` and `ShowConnectionPoints` as children
//! (`<ShowGrid>1</ShowGrid>`), and a reader also takes them as attributes. **The drawing window** is the first `Window` marked `WindowType="Drawing"` (in any case) or
//! `WindowType="1"` (`visDrawing`, Learn's number for a drawing window), the window opens a page from. A prefix on an element does not matter: a part may bind its namespace however it likes.
//!
//! **A part that holds no drawing window holds no settings**: an empty `Windows`, or one whose windows are all of another type (a stencil's,
//! which holds no flag), is read as no part is ([`WindowFlags::held_by`] gives `None`), so the drawing shows what a new drawing shows. No other window
//! stands in for the drawing window (read the first window, a stencil's among them, as one).
//!
//! [`WindowFlags::held_by`] reads the five flags of a part, and [`WindowFlags::written`] gives the part with them set, **changing nothing else of it**: a flag that holds the value
//! already is not touched (`true` and `1` are one value), one the window holds as a child or as an attribute is changed where it is, and one it lacks goes in as a child at its
//! place in the order of the children. A part with no drawing window gains one holding the flags set; [`with_drawing_window`] puts in the window of another part (a new
//! drawing's) first, so that the flags it does not set read as that window has them. Nothing here fails, and every walk is of the part's own children: the tree is the one the
//! reader built, within its caps.

use std::sync::Arc;

use crate::document::Document;
use crate::raw::{RawAttrs, RawElement, RawNode};
    /// `ShowPageBreaks`: the page breaks show (View, Show, Page Breaks; built). The engine reads it before DiaCraft's own data, which held the box
    /// in every format before (`diacraft_engine::view::page_breaks_held`).
    /// The flags of the drawing window of the windows part `root` (see the module documentation): `None` for a root that is not `Windows` and for a part that **holds no drawing
    /// window**, which holds no settings; a flag the drawing window holds no value for is `None`.
    pub fn held_by(root: &RawElement) -> Option<WindowFlags> {
        if local(&root.name) != "Windows" {
    /// See the module documentation for where each goes.
    pub fn written(&self, root: &RawElement) -> Option<RawElement> {
        if local(&root.name) != "Windows" || self.is_empty() {
            return None;
        }
        let mut out = root.clone();
        let at = out.children.iter().position(|n| matches!(n, RawNode::Element(e) if local(&e.name) == "Window" && is_drawing(e)));
/// settings, and one is made when a setting is set): the window as `from` has it, with the `ID` [`next_id`] gives for `root` and the names of it and of its child elements in
    if local(&root.name) != "Windows" || drawing_window(root).is_some() {
            RawNode::Element(el) => RawNode::Element(RawElement { name: Arc::from(format!("{prefix}{}", local(&el.name))), ..el.clone() }),
    let at =
        out.children.iter().rposition(|n| matches!(n, RawNode::Element(e) if local(&e.name) == "Window")).map_or(out.children.len(), |last| last + 1);
/// The part of an element's name after its prefix (`v:Window` is `Window`).
fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, local)| local)
}

        RawNode::Element(el) if local(&el.name) == "Window" => Some(el),
        RawNode::Element(el) if local(&el.name) == name => Some(el),
        _ => None,
    })
}

/// The text of an element: its text children, joined.
fn text_of(el: &RawElement) -> String {
    el.children
        Some(el) => value_of(&text_of(el)),
    if let Some(RawNode::Element(el)) = window.children.iter_mut().find(|n| matches!(n, RawNode::Element(e) if local(&e.name) == name)) {
        el.children = vec![RawNode::Text(Arc::from(value))];
        RawNode::Element(e) => ORDER.iter().position(|n| *n == local(&e.name)),
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::package::VsdxHeld;
        let prefixed = element(
            "v:Windows",
            &[],
            vec![RawNode::Element(element("v:Window", &[("WindowType", "Drawing")], vec![flag_element("v:ShowGrid", "1")]))],
        );
        assert_eq!(holding(element("Windows", &[], Vec::new())).window_flags(), None, "A part with no window holds no settings");
            vec![
                text("\n  "),
                RawNode::Element(element("ShowGrid", &[("x", "y")], vec![text("1")])),
                text("\n  "),
                flag_element("SnapSettings", "295"),
            ],
        assert_eq!(
            names(first_window(&WindowFlags { grid: Some(false), ..WindowFlags::default() }.written(&bare).unwrap())),
            ["Unknown", "ShowGrid"]
        );
}
