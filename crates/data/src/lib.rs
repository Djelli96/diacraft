//! Read a table for a drawing wizard or a data set from bytes supplied by the caller, and write delimited text (`csv_write.rs`) into bytes the caller keeps. The caller owns
//! file selection, authorization and the bounded read or write. Workbook relationships never access the filesystem or network, and no formula is evaluated.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod columns;
mod csv_write;
mod dates;
mod delimited;
mod encoding;
#[cfg(kani)]
mod kani_proofs;
mod range;
mod workbook;

pub use columns::{ColumnType, PREVIEW_ROWS, Preview, headings};
pub use csv_write::{BYTE_ORDER_MARK, ELLIPSIS, MAX_FIELD_CHARS, Separator, Writer, Written, write_table};
pub use encoding::Encoding;

use std::borrow::Cow;
use std::sync::Arc;
    fn text_bytes(&self) -> usize {
