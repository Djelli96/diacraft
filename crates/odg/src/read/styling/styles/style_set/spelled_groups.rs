//! The attributes of a style sheet's text whose spelling the cells do not hold: the size's and the ones of the cell `Style`.

use diacraft_container::xml::El;

use super::super::Spelled;
use super::exact_value;
use crate::read::values::names::{Names, Ns};
use crate::scripts;

/// The attributes that are held as a style sheet spelled them, where the cells would write others ([`crate::read::styling::sheets`]).
const HELD: [(Ns, &str); 10] = [
    (Ns::Fo, "font-size"),
    (Ns::Style, "font-size-asian"),
    (Ns::Style, "font-size-complex"),
    (Ns::Fo, "font-weight"),
    (Ns::Fo, "font-style"),
    (Ns::Fo, "font-variant"),
    (Ns::Style, "font-weight-asian"),
    (Ns::Style, "font-style-asian"),
    (Ns::Style, "font-weight-complex"),
    (Ns::Style, "font-style-complex"),
];

/// The attributes of the groups `Size` and `Style` that the text properties element `el` spells, the first of each name and in the order written (`names` has `el` entered). One for another script
/// type that stands without its `fo:` attribute is held with the attributes no cell reads.
pub(super) fn of<'t>(names: &Names<'t>, el: &'t El) -> Vec<Spelled> {
    let mut out: Vec<Spelled> = Vec::new();
    let attrs = names.attrs(el);
    for a in attrs.iter() {
        let Some((_, local)) = HELD.iter().find(|(ns, local)| *ns == a.ns && *local == a.local) else { continue };
        let alone = scripts::first_of(a.ns, a.local).is_some_and(|first| attrs.peek(Ns::Fo, first).is_none());
        if !alone && !out.iter().any(|s| s.ns == a.ns && s.local == *local) {
            out.push(Spelled { ns: a.ns, local, name: a.name.to_owned(), value: exact_value(&attrs, "text-properties", a).to_owned() });
        }
    }
    out
}
