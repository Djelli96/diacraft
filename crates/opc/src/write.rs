//! Writing a package: the ZIP container, from parts and a content types stream.
//!
//! [`PackageWriter`] is the other half of [`crate::Package`]. It is given the bytes of `[Content_Types].xml` first, which it writes as
//! the first item, and then the parts in the order they should have. It writes each part as it is added, so nothing is held twice.
//!
//! **What it promises**, each of which a test reads back with the reader of this crate:
//!
//! * **Only legal names and methods**. A part name is checked by the rules the reader applies: the name, as an item name, has to
//!   come back from the reader as the same part. A name the reader would refuse, two names that compare equal, and a name that is a path
//!   prefix of another are errors. The item name is the part name without its slash, with every byte outside ASCII, and every byte
//!   that is not allowed in a part name, written as `%XX`. The names added are kept once each, in the order of the reader's prefix
//!   check (`/` before every other byte), where a name is followed by every name under it: a new name is a prefix of another when the
//!   name after it is under it, and has a prefix among the names when the name before it is above it, so the check holds the names and
//!   nothing for their folders, however deep they are.
//! * **A type for every part**. A part the content types stream gives no type to is an error and not a package a reader would
//!   take for generic XML.
//! * **Local and central headers agree**: name, flags, method, version, time, date, checksum and both sizes. No data descriptor, no
//!   extra field, no comment, no encryption. Methods 0 and 8 only. The time is the first of January 1980, midnight, the earliest a ZIP
//!   can hold, so the same parts always give the same bytes (times are not content).
//! * **No ZIP64.** The format needs it past 4 GiB or 65,535 items. This crate's limits ([`crate::limits`]) read at most 50,000 parts and
//!   1 GiB of them, so a package the writer cannot hold could not be read back: it is [`WriteError::TooLarge`] or
//!   [`WriteError::TooMany`], not a file of the wrong shape.
//!
//! The ZIP container itself is written by the container crate's `ArchiveWriter`, which keeps each of the last three promises; what is
//! here is OPC: the names, the content types and the choice of method.
//!
//! **Which method**: `.png`, `.jpg`, `.jpeg`, `.gif` and the extensions of packages that are embedded whole are stored, as the
//! sample files R28 counts store them, and everything else is deflated; a part that deflate does not make smaller is stored. A part over 4 MiB is
//! deflated at the fast level, since a person waits for a save and the size of the file is not content.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fmt;

use crate::archive::{is_under, slash_first};
use crate::content_types::{self, CONTENT_TYPES_ITEM, ContentTypes};
use crate::error::OpcError;

/// Why a package could not be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteError {
    /// A part name the reader would refuse. Class `invalid_part_name`.
    InvalidPartName { name: String },
    /// Two part names that compare equal. Class `duplicate_part`.
    DuplicatePart { name: String },
    /// A part name that is a path prefix of another part's. Class `part_name_prefix`.
    PartNamePrefix { name: String },
    /// A part the content types stream gives no type. Class `missing_content_type`.
    NoContentType { name: String },
    /// A content types stream that does not read. Class `xml_malformed`.
    BadContentTypes(OpcError),
    /// More than 65,535 items: past what a plain ZIP end record holds. Class `too_many_parts`.
    TooMany,
    /// A part or the archive past 4 GiB. Class `package_too_large`.
    TooLarge,
    /// Memory for the archive could not be had. Class `out_of_memory`.
    OutOfMemory,
    /// The compressor failed. Class `zip_corrupt`.
    Compress,
}

impl WriteError {
    /// The class word, the spec's where it has one.
    pub fn class(&self) -> &'static str {
        match self {
            WriteError::InvalidPartName { .. } => "invalid_part_name",
            WriteError::DuplicatePart { .. } => "duplicate_part",
            WriteError::PartNamePrefix { .. } => "part_name_prefix",
            WriteError::NoContentType { .. } => "missing_content_type",
            WriteError::BadContentTypes(e) => e.class(),
            WriteError::TooMany => "too_many_parts",
            WriteError::TooLarge => "package_too_large",
            WriteError::OutOfMemory => "out_of_memory",
            WriteError::Compress => "zip_corrupt",
        }
    }
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WriteError::InvalidPartName { name } => write!(f, "\"{}\" cannot be the name of a part of a package", name.escape_debug()),
            WriteError::DuplicatePart { name } => write!(f, "two parts are called \"{}\", or names that differ only in case", name.escape_debug()),
            WriteError::PartNamePrefix { name } => write!(f, "the part \"{}\" is also the folder of another part", name.escape_debug()),
            WriteError::NoContentType { name } => write!(f, "the part \"{}\" has no content type", name.escape_debug()),
            WriteError::BadContentTypes(e) => write!(f, "the content types do not read: {e}"),
            WriteError::TooMany => write!(f, "the package would hold more than 65,535 parts"),
            WriteError::TooLarge => write!(f, "the package would be larger than 4 GiB"),
            WriteError::OutOfMemory => write!(f, "there is not enough memory to write the package"),
            WriteError::Compress => write!(f, "a part could not be compressed"),
        }
    }
}

impl std::error::Error for WriteError {}
struct Folded(String);
/// A package being written. See the [module documentation](self).
pub struct PackageWriter {
    archive: ArchiveWriter,
