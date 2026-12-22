//! The media type of a save: a package is a drawing (`.odg`) or a drawing
//! template (`.otg`) by the media type it states, and states it twice, in `mimetype` and in the manifest's root row. A save keeps the kind the
//! package says it is, unless [`WriteOptions::variant`](super::WriteOptions::variant) asks for the other: then **those two statements change
//! and nothing else does**, the one text each, put where the file has it.
//!
//! **A save that asks for a kind always states it**: when the kind changes, in both places; and when it is the kind the package
//! says it is already but its `mimetype` is not as R2 asks (absent, not first, deflated, with an extra field, or at odds with the root row, which
//! wins), in `mimetype`, written as R2 asks, even when the model is not edited (a census file whose `mimetype` said template under a root row
//! that said drawing was copied with the wrong `mimetype` by a save that asked for a drawing). A save that asks for nothing copies an irregular
//! `mimetype` as it is when the model is unedited, and repairs it when it is edited.
//!
//! * `mimetype` is a changed entry like any other: it keeps its place, method, date and every other header field, and only its checksum,
//!   its sizes and its bytes are new. One that is not as R2 asks is written as R2 asks, first and stored.
//! * The manifest is edited by rows, as R11 says: the root row's `manifest:media-type` value is replaced where it lies, in the quote and the
//!   spelling the file has, and no other byte of the manifest moves ([`Manifest::state_root_media`]). The same splice adds the rows a save adds.
//!   A root row that already says the kind is not touched.
//! * A save that changes the kind and cannot state it, for a manifest with no root row or one whose root row has no media type, is refused before
//!   the file is read ([`WriteError::MediaType`]); the rule is that the root row is where the package's own document is stated.
//! * A signed package is changed by it, as both statements are files its document signature covers, so the save says so.
//!
//! The model is not touched, so a retype of a drawing that was not edited writes no part, scans no part and makes one edit ([`retyped_copy`]).

use std::collections::HashSet;

use super::archive::{self, Changes};
use super::manifest::Manifest;
use super::{SaveNote, WriteError, WriteWork};
mod tests {
    use super::*;
}
