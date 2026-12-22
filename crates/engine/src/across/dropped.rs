//! What a Save As left out stays out of every save into the file it wrote.
//!
//! A Save As that is asked to leave the embedded objects or the macro project out (`drop_objects`, `drop_macros`) writes a file that does not hold them, and **the drawing keeps them**: a `.diacraft`
//! saved from it afterwards holds all. Every save into that file leaves them out again, as the Save As did, and **compares the file with the drawing as it was given to the writer, never with the
//! drawing whole**: an unedited Save is then no edit, and a real edit after the Save As is written with what was left out still out.
//!
//! * [`given`]: the drawing as the writer of a VSDX file is given it for a save into a file that lacks something: the objects of an `.odg` as the pictures they show ([`super::onto::given`]) and,
//!   for a type that cannot hold a macro project, without the parts of one.
//! * [`restore`]: after a VSDX file was written from the model with something left out, **the drawing becomes what the file reads as, with what was left out put back on it**: the shapes that showed an
//!   object of an `.odg` (the file reads them as the pictures they were written as) and the parts that the file lacks (a macro project, the files of objects). The drawing then has what a read of the
//!   file gives (the identity of its pages and its shapes in the file's own parts), which the splice writer finds the file's elements by, and holds everything it held. The baseline the next save compares
//!   with is [`given`] of it, which the file's own reading is not: a shape [`given`] changed is a picture with no relationship in the one and the file's own in the other, and the splice writer refuses a
//!   change to a picture. A save into the file gives the writer [`given`] of the drawing, and the baseline is [`given`] of the drawing that save leaves, so what the two say of an unedited shape is the same
//!   by the same rule.
    let mut stack: Vec<(&ShapeList, usize)> = vec![(list, 0)];
    while let Some(top) = stack.last_mut() {
        let level: &ShapeList = top.0;
        let Some(shape) = level.get(top.1) else {
            stack.pop();
            continue;
        };
        top.1 = top.1.saturating_add(1);
        if !shape.children.is_empty() {
            if stack.len() >= MAX_SHAPE_DEPTH {
                return Err(TOO_BIG);
            }
            stack.push((&shape.children, 0));
/// What a read of the file written from `original` says (`back`), with what was left out put back on it: see the module documentation. `left` is what [`given`] left out of the shapes of `original`.
/// `natively` names the parts of `original` the save wrote as embeddings (`diacraft_vsdx::Written::natively`): the file holds each as the embedding made from it, which `back` holds, so it is not
/// put back (put back, the drawing held the object twice, and every later file written from it held it twice).
/// `None` when the drawing cannot be told apart from the file by its pages' and shapes' `ID`s (a shape that was left out is not found in the file, or two have one `ID`): the drawing is then kept as it is.
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use diacraft_doc::{PartRole, RawAttrs};

    use super::*;

    /// rebuild that gave each shape back as itself or as the shape it was, in its place, leaves every count right. The rebuild is held to that here: no shape comes or goes, whichever
        use diacraft_doc::{Kept, Passthrough, Placed, RawNode};
}
