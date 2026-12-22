//! The new pictures of a package: a new picture shape is a `draw:frame` whose
//! `draw:image` names a new entry under `Pictures/`, and the save puts the entry in the package with a row for it in the manifest.
//!
//! **What this module decides**, each of it a rule of the save and tested as such:
//!
//! * **The type is told by the bytes**, as the reader judges a picture: PNG, JPEG, GIF and BMP, EMF, and SVG and WebP. The manifest's media type
//!   and the name's extension follow from it. A picture of another format (WMF, TIFF, anything) is refused in words and nothing is written: R51 names no media type
//!   for the others.
//! * **SVG and WebP are two images** (the SVG and WebP bullet): the original first, then the PNG that stands for it (the drawing's stand-in,
//!   `diacraft_doc::standin`), each an entry of its own.
//! * **The same bytes are one entry.** A picture that two new frames show (the same bytes, whether the model holds them once or twice) is written once and
//!   named by both frames, as the reader reads a part that many frames name as one copy (the media budget) and as a `draw:image` of a
//!   package is meant to be shared. Bytes are told equal by their length and a hash and then by a comparison of the bytes themselves, each pass charged; a
//!   hash alone would let two pictures be one. **An entry the package already holds is never reused**: that it holds the same bytes would take the entry
//!   inflated (or its checksum taken on trust), and a save reads no entry it is not told to; a picture copied from a frame of the file is written again.
//! * **The name is the writer's own and never the model's.** `Pictures/image<n>.<extension>`, the least `n` from the save's cursor up that no entry of the
//!   package, no row of its manifest and no `href` of the part being written is called, whatever the case (R7 matches exactly, but a file system that does not
//!   would write two entries as one). The cursor only moves on, so each picture costs one look in a set and the names are tried once each over the save. The name
//!   is never taken from [`diacraft_doc::Media::part`], which is the name the picture had in the file it was read from (a VSDX package names its pictures under
//!   a folder of its own format).
//! * **The package that is made must be one DiaCraft reads.** Each cap the reader holds a package to is checked before a byte is copied, and a picture that
//!   would pass one is refused in words: one picture past the container's cap for a part, more entries than it reads, more bytes than it reads over the package, more
//!   rows than the manifest may hold. The entry is deflated, and a picture that deflates past the ratio the container reads makes a package that does not open:
//!   the check of the bytes made says so, and the save is refused with that in words ([`WORDS_RATIO`]).
//! * **The bytes are not copied by the book.** It holds the model's `Arc` of them, and the archive is made from it. What the save then holds beside the model (the
//!   deflated copy and the archive being put together) is taken from the save's memory room when the picture is put in the book, before either is made.
use super::archive::Changes;
use super::own::{PageTurn, wrap_turn};
use super::scan::{Holder, PartKind, scan_part};
use super::stylemap::{GRAPHIC, Op, Val};
use super::{WriteError, WriteWork};
use crate::read::cells;
use crate::read::names::Ns;
    crate::picturetype::held_kind(bytes).map(|kind| PictureType { media: kind.media, ext: kind.ext })
    crate::picturetype::media_kind(media).map(|kind| PictureType { media: kind.media, ext: kind.ext })
/// The new pictures of one save: the entries to add, and what is needed to name each and tell one from another.
    /// The entry a picture of `bytes`, of type `ty`, is written as: the name an earlier picture of the same bytes has, else a new entry, after each cap is checked
    /// and the memory the save will hold for it is taken from its room.
    /// The least name `Pictures/image<n>.<ext>` from the cursor up that nothing takes; the cursor moves past it. Each name tried is a look in a set and a step.
mod tests {
    use super::*;

    fn arc(bytes: &[u8]) -> Arc<[u8]> {
        Arc::from(bytes)
    }
        let mut book =
            PictureBook { cursor: 1, parts_left: 10_000, bytes_left: 1 << 30, rows_left: 10_000, part_cap: 1 << 20, ..PictureBook::default() };
        assert!(matches!(
            why(OdgError::Limit { kind: LimitKind::ManifestEntries, max: 7 }),
            WriteError::Limit { what: "rows of a manifest", max: 7 }
        ));
}
