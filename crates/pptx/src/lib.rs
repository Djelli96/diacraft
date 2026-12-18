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

/// The most slides of a deck, hidden ones included: as many as a drawing may have pages.
pub const MAX_SLIDES: usize = 1_000;
/// The most bytes of the finished file.
pub const MAX_BYTES: usize = 512 * 1024 * 1024;
/// The width of a slide in EMU, 914,400 to the inch.
pub const SLIDE_WIDTH: u32 = 12_192_000;
/// The height of a slide in EMU.
pub const SLIDE_HEIGHT: u32 = 6_858_000;

/// What a part takes in the file beside its own bytes, at most: its two headers, each with its name.
const PART_OVERHEAD: usize = 512;

/// Why a presentation could not be written. The caller writes nothing to the disk until it has the whole file.
#[derive(Debug)]
pub enum Error {
    /// A deck of no slides.
    NoSlides,
    /// More than [`MAX_SLIDES`] slides.
    TooManySlides,
    /// The slides added are not as many as the deck was started for.
    Unfinished,
    /// A picture with no bytes, or a page with no size.
    NoPicture,
    /// The file would pass [`MAX_BYTES`].
    TooLarge,
    /// The package could not be written.
    Package(WriteError),
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSlides => out.write_str("a presentation needs at least one slide"),
            Self::TooManySlides => write!(out, "a presentation holds at most {MAX_SLIDES} slides"),
            Self::Unfinished => out.write_str("the slides are not as many as the presentation was started for"),
            Self::NoPicture => out.write_str("a slide has no picture"),
            Self::TooLarge => write!(out, "the presentation would be larger than {} MiB", MAX_BYTES / (1024 * 1024)),
            Self::Package(why) => fmt::Display::fmt(why, out),
        }
    }
}

impl std::error::Error for Error {}

impl From<WriteError> for Error {
    fn from(why: WriteError) -> Self {
        Self::Package(why)
    }
}

/// The package, and the bytes it may still take.
struct Parts {
    package: PackageWriter,
    left: usize,
}

impl Parts {
    fn start(content_types: &str, most: usize) -> Result<Self, Error> {
        let mut parts = Self { package: PackageWriter::new(content_types.as_bytes())?, left: most };
        parts.charge(content_types.len())?;
        Ok(parts)
    }

    fn charge(&mut self, bytes: usize) -> Result<(), Error> {
        self.left = self.left.checked_sub(bytes.saturating_add(PART_OVERHEAD)).ok_or(Error::TooLarge)?;
        Ok(())
    }

    fn add(&mut self, name: &str, bytes: &[u8]) -> Result<(), Error> {
        self.charge(bytes.len())?;
        Ok(self.package.add(name, bytes)?)
    }
}

/// A presentation made one slide at a time.
pub struct Deck {
    parts: Parts,
    /// `docProps/app.xml` up to the counts of slides, which end it.
    app: String,
    slides: usize,
    added: usize,
    hidden: usize,
    left_out: Vec<String>,
}

impl Deck {
    /// Starts a deck of `slides` slides that holds `properties`.
    pub fn new(slides: usize, properties: &Properties<'_>) -> Result<Self, Error> {
        Self::with_room(slides, properties, MAX_BYTES)
    }

    fn with_room(slides: usize, properties: &Properties<'_>, most: usize) -> Result<Self, Error> {
        match slides {
            0 => return Err(Error::NoSlides),
            1..=MAX_SLIDES => {}
            _ => return Err(Error::TooManySlides),
        }
        let custom = properties::custom(&properties.custom);
        let mut parts = Parts::start(&xml::content_types(slides, custom.part.is_some()), most)?;
        for (name, text) in xml::fixed_parts(slides, custom.part.is_some()) {
            parts.add(name, text.as_bytes())?;
        }
        parts.add("/docProps/core.xml", properties::core(properties).as_bytes())?;
        if let Some(part) = custom.part {
            parts.add("/docProps/custom.xml", part.as_bytes())?;
        }
        Ok(Self { parts, app: properties::app(properties), slides, added: 0, hidden: 0, left_out: custom.left_out })
    }

    /// Adds the next slide.
    pub fn add(&mut self, slide: &Slide<'_>) -> Result<(), Error> {
        if self.added == self.slides {
            return Err(Error::Unfinished);
        }
        let number = self.added.saturating_add(1);
        let part = slide::part(slide).filter(|_| !slide.png.is_empty()).ok_or(Error::NoPicture)?;
        self.parts.add(&format!("/ppt/slides/slide{number}.xml"), part.as_bytes())?;
        self.parts.add(&format!("/ppt/slides/_rels/slide{number}.xml.rels"), xml::slide_relationships(number).as_bytes())?;
        self.parts.add(&format!("/ppt/media/image{number}.png"), slide.png)?;
        self.added = number;
        self.hidden = self.hidden.saturating_add(usize::from(slide.hidden));
        Ok(())
    }

    /// The names of the custom properties a presentation cannot hold, at most 20.
    pub fn properties_left_out(&self) -> &[String] {
        &self.left_out
    }

    /// The whole file, once every slide is in.
    pub fn finish(mut self) -> Result<Vec<u8>, Error> {
        if self.added != self.slides {
            return Err(Error::Unfinished);
        }
        let app = properties::app_end(self.app, self.slides, self.hidden);
        self.parts.add("/docProps/app.xml", app.as_bytes())?;
        Ok(self.parts.package.finish()?)
    }
}

#[cfg(test)]
mod tests;
