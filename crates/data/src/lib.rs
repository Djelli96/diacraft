//! Read wizard input from bytes supplied by the caller. The caller owns file selection,
//! authorization and the bounded read. Workbook relationships never access the filesystem or network.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod delimited;
mod range;
mod workbook;

use std::borrow::Cow;
use std::sync::Arc;

/// Encoded bytes. A caller reading from a file must also enforce this limit before allocation.
pub const MAX_INPUT_BYTES: usize = 16 << 20;
/// Counts include the header row and every blank in a rectangular selection.
pub const MAX_ROWS: usize = 16_384;
pub const MAX_COLUMNS: usize = 256;
pub const MAX_CELLS: usize = 262_144;
pub const MAX_CELL_BYTES: usize = 65_536;
pub const MAX_TABLE_TEXT_BYTES: usize = 16 << 20;
pub const MAX_SHEETS: usize = 64;
/// Maximum number of defined names (in addition to the sheet list).
pub const MAX_DEFINED_NAMES: usize = 256;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("table limit exceeded: {0}")]
    Limit(&'static str),
    #[error("invalid table: {0}")]
    Invalid(&'static str),
    #[error("the table has no data rows")]
    Empty,
    #[error("unknown table selection")]
    Selection,
    #[error("the field is missing")]
    MissingField,
    #[error("multiple columns have that heading; use the column index")]
    AmbiguousField,
    #[error("{0}")]
    Package(#[from] diacraft_opc::OpcError),
    #[error("{0}")]
    Xml(#[from] diacraft_opc::XmlError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Csv,
    Tsv,
    Xlsx,
}

/// Delimited fields are literal text, including IDs with leading zeroes. Workbook values are
/// stored cell values. Numeric formatting does not change a number; formulas use only saved results.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Blank,
    Text(Arc<str>),
    Number(f64),
    Boolean(bool),
    Date(Arc<str>),
    Error(Arc<str>),
}

impl Cell {
    /// Unformatted value for a field label or an identity mapping.
    pub fn display(&self) -> Cow<'_, str> {
        match self {
            Self::Blank => Cow::Borrowed(""),
            Self::Text(s) | Self::Date(s) | Self::Error(s) => Cow::Borrowed(s),
            Self::Number(n) => Cow::Owned(n.to_string()),
            Self::Boolean(b) => Cow::Borrowed(if *b { "TRUE" } else { "FALSE" }),
        }
    }

    fn text_bytes(&self) -> usize {
        match self {
            Self::Text(s) | Self::Date(s) | Self::Error(s) => s.len(),
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind {
    Text,
    Worksheet,
    NamedRange,
}

/// Use the position in `Source::choices` to select. A worksheet and a range may share a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub kind: SourceKind,
    pub name: String,
    /// Worksheet containing the selected cells.
    pub sheet: Option<String>,
    /// For sheet-local names, the sheet in which the name was defined.
    pub scope: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// Column indices are stable even when headings are blank or duplicated.
    pub headers: Vec<String>,
    /// Every row has the same width as `headers`.
    pub rows: Vec<Vec<Cell>>,
}

impl Table {
    /// Resolve one exact heading. An ambiguous name is an error; a UI can still map by position.
    pub fn field(&self, name: &str) -> Result<usize, Error> {
        let mut matches = self.headers.iter().enumerate().filter(|(_, h)| h.as_str() == name);
        let (index, _) = matches.next().ok_or(Error::MissingField)?;
        if matches.next().is_some() {
            return Err(Error::AmbiguousField);
        }
        Ok(index)
    }
}

pub struct Source {
    choices: Vec<Choice>,
    input: Input,
}

enum Input {
    Text(Vec<Vec<Cell>>),
    Workbook(Box<workbook::Workbook>),
}

impl Source {
    pub fn open(format: Format, bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() > MAX_INPUT_BYTES {
            return Err(Error::Limit("input bytes"));
        }
        match format {
            Format::Xlsx => {
                let (book, choices) = workbook::Workbook::open(bytes)?;
                Ok(Self { choices, input: Input::Workbook(Box::new(book)) })
            }
            Format::Csv | Format::Tsv => {
                let rows = delimited::read(bytes, if format == Format::Csv { ',' } else { '\t' })?;
                Ok(Self {
                    choices: vec![Choice { kind: SourceKind::Text, name: "Table".to_owned(), sheet: None, scope: None }],
                    input: Input::Text(rows),
                })
            }
        }
    }

    pub fn choices(&self) -> &[Choice] {
        &self.choices
    }

    /// Interpret the first selected row as headings, or generate positional headings and keep all rows.
    pub fn table(&self, choice: usize, first_row_headers: bool) -> Result<Table, Error> {
        self.choices.get(choice).ok_or(Error::Selection)?;
        let rows = match &self.input {
            Input::Text(rows) => rows.clone(),
            Input::Workbook(book) => book.rows(choice)?,
        };
        let width = rows.first().ok_or(Error::Empty)?.len();
        let mut rows = rows.into_iter();
        let headers = if first_row_headers {
            rows.next().ok_or(Error::Empty)?.iter().map(|v| v.display().into_owned()).collect()
        } else {
            (1..=width).map(|i| format!("Column {i}")).collect()
        };
        if rows.len() == 0 {
            return Err(Error::Empty);
        }
        Ok(Table { headers, rows: rows.collect() })
    }
}
