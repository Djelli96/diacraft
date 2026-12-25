//! The relationship rows of one new part.

use diacraft_doc::ShapeList;
use diacraft_opc::name::fold;

use super::lead::Lead;

/// The most characters of a page's name that a warning repeats.
const MAX_NAME_CHARS: usize = 80;

/// What a shape of a new part is written without.
#[derive(Clone, Copy, Debug)]
pub(in crate::write) enum Without {
    /// The drawing holds two things or more that its relationship may lead to ([`super::Led::Unclear`]).
    Unclear,
    /// Its relationship leads to nothing that is found.
    NotFound,
}

/// The rows a new part is given for its shapes, in order, with their ids, and the shapes written in its place when a `Rel` was given or changed.
#[derive(Default)]
pub(in crate::write) struct Carried {
    pub rows: Vec<(String, Lead)>,
    pub shapes: Option<ShapeList>,
    /// How many shapes are written without what their relationships lead to for each reason ([`Without`]).
    pub(super) unclear: usize,
    pub(super) not_found: usize,
}

impl Carried {
    /// The parts inside the package the rows lead to, folded.
    pub(in crate::write) fn reached(&self) -> impl Iterator<Item = String> + '_ {
        self.rows.iter().filter(|(_, lead)| !lead.external).map(|(_, lead)| fold(&lead.target))
    }

    /// What the save says of the shapes written without their objects: `what` the part is made for, a page or a master, and its name. Nothing when there are none.
    pub(in crate::write) fn words(&self, what: &str, name: &str) -> Vec<String> {
        let name: String = name.chars().take(MAX_NAME_CHARS).collect();
        let mut said = Vec::new();
        if let Some((shapes, was, their, one)) = counted(self.unclear) {
            said.push(format!(
                "{shapes} of the {what} \"{name}\" {was} saved without {their}: more than one object fits {one}, and the drawing does not say which is the right one"
            ));
        }
        if let Some((shapes, was, their, one)) = counted(self.not_found) {
            said.push(format!("{shapes} of the {what} \"{name}\" {was} saved without {their}: what {one} led to was not found"));
        }
        said
    }
}

/// The words for `n` shapes: how many there are, "was" or "were", their objects, and each of them. `None` for none.
fn counted(n: usize) -> Option<(String, &'static str, &'static str, &'static str)> {
    match n {
        0 => None,
        1 => Some(("1 shape".to_owned(), "was", "its embedded object", "it")),
        n => Some((format!("{n} shapes"), "were", "their embedded objects", "each of them")),
    }
}
