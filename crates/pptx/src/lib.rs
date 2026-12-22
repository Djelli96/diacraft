//! Writes a presentation (`.pptx`): one wide slide for each page of a drawing, with the page's name as its title and the page's picture under it.
//!
//! The rules are. This crate knows nothing of a drawing: the caller gives it names, sizes, finished PNGs and the document's properties, one slide at a time, so
//! no more than one page is ever held as pixels. It reads no clock: the same input gives the same bytes.
//!
//! * `xml`: the parts that are the same in every deck, and the lists of slides.
//! * `slide`: a slide, its title and where its picture sits.
//! * `properties`: the three parts of document properties.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use std::fmt;

use diacraft_opc::{PackageWriter, WriteError};

#[cfg(kani)]
mod kani_proofs;
mod properties;
mod slide;
mod xml;

pub use properties::{CustomKind, CustomProperty, Properties};
pub use slide::Slide;

    /// More than [`MAX_SLIDES`] slides.
    /// The file would pass [`MAX_BYTES`].
/// The package, and the bytes it may still take.
struct Parts {
    package: PackageWriter,
    left: usize,
}

impl Parts {
    fn start(content_types: &str, most: usize) -> Result<Self, Error> {

    fn add(&mut self, name: &str, bytes: &[u8]) -> Result<(), Error> {
}

    hidden: usize,

#[cfg(test)]
mod tests;
