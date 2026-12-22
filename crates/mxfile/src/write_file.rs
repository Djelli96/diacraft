//! A whole draw.io file, written (W-R1 to W-R13): the `mxfile` element and a `diagram` for each page, each page's model as its XML or
//! compressed (W-R4), the root, the layers and the cells with their wrappers and geometry (W-R6 to W-R11). The caller says what every cell is; this module says how
//! it is written. It is the file beside the selection writer of [`crate::write`], and shares its cell, its escaping, its numbers and its style strings.
//!
//! **W-R12, the budgets: it never writes a file its own reader refuses**. The pages and the cells of every page are counted before anything is written; each
//! attribute is measured as it will be written before it is, and the page's and the file's bytes, elements and XML items are held as the text grows, so that nothing
//! past a cap is held. A compressed page is measured as the reader measures it (the percent-encoded text it inflates to), and is written as stored blocks where
//! DEFLATE would pass the reader's ratio.
//!
//! The reader's budgets of work ([`crate::Limits::max_read_work`]) and of memory ([`crate::Limits::max_model_bytes`]) count what it walks and what it makes, which only a
//! read can tell: an outline of a few hundred bytes can read back as many rows. So every file is read back by the reader itself before it is given, and refused in the
//! reader's words when the reader refuses it.
//!
//! **W-R13, the same file gives the same bytes**: no time, no random id, and nothing written in an order that a hash map chooses.

use std::collections::{HashMap, HashSet};
use std::io::Write as _;

use crate::decode::keep_char;
use crate::embed::{self, Image};
use crate::error::{shown, size_words};
use crate::write::{Cell, MAX_CELLS, Point, Shape, WriteError, encode_component, escape, escaped_len, number, share, style};

    /// `agent` (W-R2): "DiaCraft <version>".
            layers: Vec::new(),
            cells: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
}

/// A text of XML as it grows, within the caps: the file's, or one page's model.
struct Out<'a> {
    text: String,
    limits: &'a FileLimits,
    fn new(limits: &'a FileLimits) -> Self {
    fn raw(&mut self, markup: &str) -> Result<(), FileWriteError> {
    fn open(&mut self, name: &str) -> Result<(), FileWriteError> {
    fn attr(&mut self, name: &str, value: &str) -> Result<(), FileWriteError> {
    fn properties(&mut self, properties: &[(String, String)]) -> Result<(), FileWriteError> {
    /// The root cell `0`, a wrapper when the page has data (W-R6).
    fn root_cell(&mut self, data: &[(String, String)]) -> Result<(), FileWriteError> {
        if data.is_empty() {
    /// The layers, or the one layer of a page that names none (W-R6).
    fn layers(&mut self, layers: &[Layer]) -> Result<(), FileWriteError> {
        }
        Ok(())
    }

    /// One model of `cells` under the layer `1`, held to the caps of a page.
    fn cells_model(&mut self, cells: &[FileCell]) -> Result<(), FileWriteError> {
        self.root_cell(&[])?;
        let wrapped = cell.link.is_some() || wrapper.tooltip.is_some() || wrapper.placeholders || !wrapper.properties.is_empty();
        if wrapped {
            self.open("UserObject")?;
            self.attr("label", &cell.label)?;
            if let Some(link) = &cell.link {
            self.properties(&wrapper.properties)?;
        self.root_cell(&page.data)?;
        self.attr(crate::file::UNITS_ATTRIBUTE, &page.units)?;
    fn plain_page(&mut self, page: &Page) -> Result<(), FileWriteError> {
    fn compressed_page(&mut self, page: &Page, decoded: &mut usize) -> Result<(), FileWriteError> {
        self.raw(&base64(&packed))?;
        self.raw("</diagram>")?;
        self.end_page();
        Ok(())
    }
}

/// Standard Base64 (RFC 4648 §4) with its padding and no line breaks.
pub(crate) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3).saturating_mul(4));
    for chunk in bytes.chunks(3) {
        let byte = |at: usize| u32::from(chunk.get(at).copied().unwrap_or(0));
        let bits = (byte(0) << 16) | (byte(1) << 8) | byte(2);
        let symbol = |shift: u32| char::from(ALPHABET.get(((bits >> shift) & 63) as usize).copied().unwrap_or(b'A'));
        out.push(symbol(18));
        out.push(symbol(12));
        out.push(if chunk.len() > 1 { symbol(6) } else { '=' });
        out.push(if chunk.len() > 2 { symbol(0) } else { '=' });
    }
    out
}
struct Names {
    fn take(&mut self, name: &str) -> String {
mod tests {
    use super::*;

    /// RFC 4648 §10's vectors.
    #[test]
    fn base64_is_the_standards() {
        for (bytes, text) in
            [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")]
        {
            assert_eq!(base64(bytes.as_bytes()), text);
        }
        assert_eq!(base64(&[0xFB, 0xEF, 0xFF]), "++//");
    }
}
