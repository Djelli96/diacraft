//! A report written to a CSV file.
//!
//! The scan is the run's (`scan.rs`, [`walk_page`]): the same definitions, the same matching and the same columns, so a file holds the rows a table would.
//! The four process lists take their order from [`matches_by_text`]: each page's records go by Displayed Text, and the pages keep the drawing's order.
//! What differs is what is kept. **A cell is not cut at the table's 160 characters**: it is plain text whole, and the file's writer (`diacraft_data::Writer`)
//! cuts a field at the length a spreadsheet's cell holds and counts it. The scan reads one page, or every foreground page in order (a background page is
//! not read), with a **Page** column first for the latter. Every record goes into the writer as it is made, so the rows are never held twice. The heading
//! is the report's columns, written before the first record.
//!
//! **Inventory** counts each page's shapes by kind (`inventory.rs`) and writes a record for each kind once the page is read: the kinds of a page in
//! name order, and with every page a record for each page and kind. `matched` counts the shapes counted.
//!
//! **Caps**: [`MAX_EXPORT_PAGE_SHAPES`] shapes read on a page, [`MAX_EXPORT_SHAPES`] in all, [`MAX_EXPORT_RECORDS`] records and
//! [`MAX_EXPORT_BYTES`] bytes in the file. Past one the scan stops and the file holds the records kept; the answer says which cap in its notes, and a note is never
//! written into the file.

use diacraft_data::{Error as DataError, Separator, Writer};
use diacraft_doc::{Document, Page, ShapeRef};

use super::defs::{Column, Report, Rows};
use super::inventory::Tally;
use super::inventory::with_what_it_counts;
use super::scan::{Cells, End, MAX_REPORT_SHAPES, Reads, cell, columns_of, fields_at, matches_by_text, plain_whole, unread_note, walk_page};
use crate::draw::worked::Worked;
use crate::draw::{Problem, Reader};

/// The most shapes an export reads on one page.
pub const MAX_EXPORT_PAGE_SHAPES: usize = MAX_REPORT_SHAPES;
/// The most shapes an export reads in all, every page counted.
pub const MAX_EXPORT_SHAPES: usize = 200_000;
/// The most records a file holds, the header not counted.
pub const MAX_EXPORT_RECORDS: usize = 100_000;
/// The most bytes a file holds: 64 MiB.
pub const MAX_EXPORT_BYTES: usize = 64 << 20;
/// The heading of the column that names the page of each record, first when an export reads every page.
pub const PAGE_HEADING: &str = "Page";

/// What an export reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// The page with this id, a background page too (a person named it).
    Page(u32),
    /// Every foreground page, in the order of the drawing.
    AllPages,
}

/// The caps of an export, so that a test can hold them small.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub page_shapes: usize,
    pub shapes: usize,
    pub records: usize,
    pub bytes: usize,
}

impl Limits {
    /// The caps.
    pub const STANDARD: Limits =
        Limits { page_shapes: MAX_EXPORT_PAGE_SHAPES, shapes: MAX_EXPORT_SHAPES, records: MAX_EXPORT_RECORDS, bytes: MAX_EXPORT_BYTES };
}

/// What an export made.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Exported {
    /// The file: empty when no record was written (nothing matched).
    pub bytes: Vec<u8>,
    /// How many pages the scan read.
    pub pages: usize,
    /// How many shapes matched, the one that went past a record cap counted.
    pub matched: usize,
    /// How many records the file holds, the header not counted.
    pub rows: usize,
    /// How many shapes the scan read.
    pub read: usize,
    /// Whether a cap stopped the scan: the records are the first ones.
    pub cut: bool,
    /// What the caller is told besides: a cap met, fields guarded or cut, a shape whose data could not be read.
    pub notes: Vec<String>,
}

/// One more on a count.
fn bump(count: &mut usize) {
    *count = count.saturating_add(1);
}

/// The words of the heading record: the columns' labels, with the Page column first for every page.
fn header(columns: &[Column], all: bool) -> Vec<String> {
    let mut heading: Vec<String> = Vec::new();
    if all {
        heading.push(PAGE_HEADING.to_owned());
    }
    heading.extend(columns.iter().map(|c| c.label.to_owned()));
    heading
}

/// The pages `scope` reads, or a problem for a page that is not there.
fn pages_of(doc: &Document, scope: Scope) -> Result<Vec<&Page>, Problem> {
    match scope {
        Scope::Page(id) => Ok(vec![doc.page(id).ok_or_else(|| Problem::bad(format!("there is no page {id}")))?]),
        Scope::AllPages => Ok(doc.pages.iter().map(|p| &**p).filter(|p| !p.background).collect()),
    }
}

/// What the writer's refusal of a record means here: the cap of bytes, or something that cannot be (a record of the wrong width).
fn is_byte_cap(error: &DataError) -> bool {
    matches!(error, DataError::Limit("file bytes"))
}

/// What writing one record came to.
enum Wrote {
    /// The record is in the file: go on.
    Kept,
    /// A cap stopped the export, and the notes say which.
    Capped,
    /// The writer refused the record for another reason.
    Broken(DataError),
}

/// Writes `record` unless the cap of records or of bytes stops it; counts it in `out` when it is kept.
fn write_record(writer: &mut Writer, record: &[String], limits: Limits, out: &mut Exported) -> Wrote {
    if out.rows >= limits.records {
        out.cut = true;
        out.notes.push(format!("More than {} shapes match: the file holds the first {} records.", limits.records, limits.records));
        return Wrote::Capped;
    }
    match writer.record(record) {
        Ok(()) => {
            bump(&mut out.rows);
            Wrote::Kept
        }
        Err(e) if is_byte_cap(&e) => {
            out.cut = true;
            out.notes.push(format!("The file reached its limit of {} MiB: it holds the records before that.", limits.bytes >> 20));
            Wrote::Capped
        }
        Err(e) => Wrote::Broken(e),
    }
}

/// Inventory's records of one page, whose shapes `tally` counted, in the order of its rows; with every page each begins with the page's
/// `name`. → whether to go on to the next page.
fn write_kinds(
    doc: &Document,
    writer: &mut Writer,
    tally: &Tally,
    page: Option<&str>,
    limits: Limits,
    out: &mut Exported,
) -> Result<bool, DataError> {
    for (kind, n) in tally.rows(doc) {
        let mut record: Vec<String> = Vec::with_capacity(3);
        if let Some(name) = page {
            record.push(name.to_owned());
        }
        record.push(kind);
        record.push(n.to_string());
        match write_record(writer, &record, limits, out) {
            Wrote::Kept => {}
            Wrote::Capped => return Ok(false),
            Wrote::Broken(e) => return Err(e),
        }
    }
    Ok(true)
}

/// The record of the shape at `at`: the page's `name` first with every page, then a cell for each column, whole.
fn record_of(doc: &Document, worked: &Worked<'_>, at: &ShapeRef, columns: &[Column], name: Option<&str>, unread: &mut usize) -> Vec<String> {
    let fields = fields_at(doc, at, unread);
    let mut record: Vec<String> = Vec::with_capacity(columns.len().saturating_add(1));
    if let Some(name) = name {
        record.push(name.to_owned());
    }
    record.extend(columns.iter().map(|c| cell(worked, at, &fields, c, Cells::Whole)));
    record
}

/// Writes the records of `matches` in their order, until a cap stops the export. → whether to go on to the next page.
fn write_matches(
    writer: &mut Writer,
    matches: &[ShapeRef],
    mut record: impl FnMut(&ShapeRef) -> Vec<String>,
    limits: Limits,
    out: &mut Exported,
) -> Result<bool, DataError> {
    for here in matches {
        out.matched = out.matched.saturating_add(1);
        match write_record(writer, &record(here), limits, out) {
            Wrote::Kept => {}
            Wrote::Capped => return Ok(false),
            Wrote::Broken(e) => return Err(e),
        }
    }
    Ok(true)
}

/// Reads `scope` of `doc` for `report` and writes the file, with the caps in `limits`.
pub fn export(doc: &Document, scope: Scope, report: &Report, separator: Separator, limits: Limits) -> Result<Exported, Problem> {
    let all = matches!(scope, Scope::AllPages);
    let pages = pages_of(doc, scope)?;
    let reader = Reader::new(doc);
    let worked = reader.worked();
    let failed = |e: DataError| Problem::failed(format!("the file could not be made: {e}"));
    let mut writer = Writer::new(separator, limits.bytes).map_err(failed)?;
    let mut reads = Reads { page_cap: limits.page_shapes, total_cap: limits.shapes, total: 0 };
    let columns = columns_of(report);
    writer.record(&header(&columns, all)).map_err(failed)?;
    let mut out = Exported::default();
    let mut unread = 0_usize;
    let mut broken: Option<DataError> = None;
    for page in pages {
        out.pages = out.pages.saturating_add(1);
        let name = plain_whole(&page.name);
        let mut tally = Tally::default();
        let page_name = all.then_some(name.as_str());
        let end = if report.rows == Rows::EachShapeByText {
            let (matches, end) = matches_by_text(worked, page.id, &page.shapes, report, &mut reads);
            let record = |here: &ShapeRef| record_of(doc, worked, here, &columns, page_name, &mut unread);
            if write_matches(&mut writer, &matches, record, limits, &mut out).map_err(failed)? { end } else { End::Stopped }
        } else {
            walk_page(worked, page.id, &page.shapes, report, &mut reads, |here, shape| {
                if report.rows == Rows::ByMaster {
                    tally.add(&reader, here, shape);
                    return true;
                }
                out.matched = out.matched.saturating_add(1);
                let record = record_of(doc, worked, here, &columns, page_name, &mut unread);
                match write_record(&mut writer, &record, limits, &mut out) {
                    Wrote::Kept => true,
                    Wrote::Capped => false,
                    Wrote::Broken(e) => {
                        broken = Some(e);
                        false
                    }
                }
            })
        };
        if let Some(e) = broken.take() {
            return Err(failed(e));
        }
        // Inventory's records of the page, once it is read: what was counted, a cap met included.
        if report.rows == Rows::ByMaster {
            out.matched = out.matched.saturating_add(tally.counted());
            let going_on = write_kinds(doc, &mut writer, &tally, page_name, limits, &mut out).map_err(failed)?;
            if !going_on {
                break;
            }
        }
        match end {
            End::Done => {}
            End::PageCap => {
                out.cut = true;
                out.notes.push(format!(
                    "A page holds more than {} shapes: the export read the first {} of it and stopped.",
                    limits.page_shapes, limits.page_shapes
                ));
                break;
            }
            End::TotalCap => {
                out.cut = true;
                out.notes
                    .push(format!("The pages hold more than {} shapes: the export read the first {} and stopped.", limits.shapes, limits.shapes));
                break;
            }
            End::Stopped => break,
        }
    }
    out.read = reads.total;
    if unread > 0 {
        out.notes.push(unread_note(unread));
    }
    let written = writer.finish();
    if written.guarded > 0 {
        let n = written.guarded;
        out.notes.push(format!(
            "{n} {} a spreadsheet would run as a formula got a quote before {}, so the file shows {} as text.",
            if n == 1 { "field that" } else { "fields that" },
            if n == 1 { "it" } else { "them" },
            if n == 1 { "it" } else { "them" },
        ));
    }
    if written.cut > 0 {
        let n = written.cut;
        out.notes.push(format!(
            "{n} {} longer than {} characters, the most a spreadsheet's cell holds, and {} cut with an ellipsis.",
            if n == 1 { "field was" } else { "fields were" },
            diacraft_data::MAX_FIELD_CHARS,
            if n == 1 { "was" } else { "were" },
        ));
    }
    if out.rows > 0 {
        out.bytes = written.bytes;
    }
    Ok(out)
}

/// The words an export that matches nothing answers, when the scan read `read` shapes, in the form of `report.run`'s: the report's name in quotes, and
/// nothing was written.
pub fn nothing_matched(report: &Report, scope: Scope, read: usize) -> String {
    let words = match scope {
        Scope::Page(_) => format!("No shape on the page matches the report \"{}\", so no file was written.", report.name),
        Scope::AllPages => format!("No shape on any page matches the report \"{}\", so no file was written.", report.name),
    };
    with_what_it_counts(report, read, words)
}
