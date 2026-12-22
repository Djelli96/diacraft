//! The attributes of one start tag, found and changed in place (an attribute of a changed element that no
//! changed cell feeds keeps its bytes; an attribute is rewritten only when its cells changed). A value is replaced between its quotes, an
//! attribute taken out is taken out with the white space before it, and one added is put after the last attribute of the tag, as the file's
//! own attributes are written: nothing else of the tag moves.
//!
//! **Names are found by namespace and not by prefix**, as the reader finds them (`read::names::Attrs`): the first attribute of the tag that is
//! `local` in the namespace `ns`, whatever its prefix, so a file that binds `svg` to the W3C URI has its `svg:x` found
//! and its value replaced under the name it has. **A name the writer adds is never written under a prefix the file binds to another URI**
//! The least prefix bound in scope to ODF's own namespace is used; where there is none, ODF's namespace is declared on the
//! tag under a prefix of its own, `svg1`, `svg2`, ..., and the file's own bindings are left as they are. **The declaration is made once for a tag**, however many edits of
//! it add a name (a connector's ends and then its path are two edits, each with a `TagEdit` of its own): the splicer keeps the declarations the edits made
//! ([`Splicer::declare`]). **Only attributes the ownership table owns are written** ([`owns`](crate::write::own::owns)).
use super::scan::{DRAW_URI, SVG_URI, Scopes};
use super::splice::{Splicer, escape_value, escaped_len};
use super::{WriteError, WriteWork};
use crate::read::names::Ns;
use crate::write::own::owns;

/// A fault the unit tests inject into what the editor writes, to show that the check of the bytes made catches it: a value the
/// reader refuses, or an attribute written twice. Nothing of it is in a build that ships.
#[cfg(test)]
pub(crate) mod fault {
    use std::cell::Cell;

    thread_local! {
        pub(crate) static INJECTED: Cell<Fault> = const { Cell::new(Fault::Off) };
    pub(crate) fn text(text: &str) -> String {
        if INJECTED.get() == Fault::Unreadable { "garbled".to_owned() } else { text.to_owned() }
    }

    pub(crate) fn repeated() -> bool {
        INJECTED.get() == Fault::Repeated
    }

    pub(crate) fn declared_twice() -> bool {
        INJECTED.get() == Fault::DeclaredTwice
    }
}
        Ns::Fo => Some(("fo", super::scan::FO_URI)),
        Ns::Style => Some(("style", super::scan::STYLE_URI)),
        Ns::Text => Some(("text", super::scan::TEXT_URI)),
        Ns::Dr3d => Some(("dr3d", super::scan::DR3D_URI)),
        Ns::Diacraft => Some((crate::ext::names::PREFIX, super::scan::DIACRAFT_URI)),
        _ => None,
    }
}

    /// the text of the bytes and not the name the reader gives the shape (the milestone-1: an id written with a tab was `&#9;`, which the reader keeps, and
    /// the shape's own `id<TAB>9` was `id 9` to it). The work is the value's length, which the tag's scan counted.
    /// where the file binds `svg` to the W3C namespace, a `svg:width` is replaced under that binding (this edits what the file already
    /// says, and governs only the attributes the writer adds, [`TagEdit::add`]).
        #[cfg(test)]
        let text = fault::text(text);
        #[cfg(test)]
        let text = text.as_str();
        splicer.replace(a.value.0, a.value.1, escape_value(text, a.quote));
        #[cfg(test)]
        if fault::repeated() {
                        #[cfg(test)]
                        if fault::declared_twice() {
        #[cfg(test)]
        let text = fault::text(text);
        #[cfg(test)]
        let text = text.as_str();
        splicer.insert(self.parts.attrs_end, format!(" {prefix}:{local}=\"{}\"", escape_value(text, b'"')));
        #[cfg(test)]
        if fault::repeated() {
#[cfg(test)]
mod tests {
}
