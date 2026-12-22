//! Offline help for an app, all of it bounded and none of it networked.
//!
//! The crate holds what an app needs to show its own help, and what its tests and its checker need to hold that help to the rules:
//!
//! * [`md`] reads **Help Markdown**, a narrow subset of Markdown (headings, paragraphs, lists of two levels, a note, a code block, a table, a picture, and the inlines emphasis,
//!   code and links), with a header of `key: value` lines ([`header`]). The parser that checks a topic in CI is the one that renders it in the app, so what passes the check is
//!   what the pane draws. It is linear in the bytes of a topic (one pass over the lines, one over the characters of each block, no backtracking), and every rule it holds a topic
//!   to is a [`Code`] of a [`Problem`] with its line.
//! * [`catalog`] reads a **help catalog**, one language's translations of a topic's segments (tab-separated rows), and [`catalog::translate`] puts them into a topic; a segment
//!   with no translation, or a translation that changes a link or a code span, leaves the English. It also packs topics into one file for the web and reads that file back.
//! * [`fold`] folds text for matching (the language's own lower case, decomposition with the combining marks dropped, white space collapsed) and cuts a query to its cap.
//! * [`rank`] ranks commands against a query: every query word must be the start of a word of the label, of its place, or of one of its keywords, in the display language or in
//!   English; the label that starts with the query comes first, then recency, then the host's order. [`index`] does the same for the topics' words.
//! * [`tables`] reads the three small tables of a help tree: **tips** (a description and keywords for each control and command), the **map** (the topic of each place of the
//!   window) and the **sections** of the help home.
//! * [`url`] decides which web addresses a link may open and makes the address of a feedback page, [`chord`] reads and shows the keys a help text names, and [`nav`] holds the
//!   history of the places a person has been and the movement between the rows of a list.
//! * [`host`] holds the values of the app that uses the crate (the sites a link may open, the repository a feedback address names, where the help tree is), in one file.
//! * [`Bundle`] is a help tree read for use: [`embedded`] is the tree this crate was built with (the desktop programs embed it; the browser embeds only the tables),
//!   [`from_parts`] builds one from text the caller has (the web's fetched file, a test).
//!
//! **Nothing here panics, opens a file or a connection, or runs without bound.** Every size has a named constant below, the same for every path a text can arrive by (the
//! embedded tree, a fetched file, a contributor's folder), and a text past one is refused whole or cut as the constant says, with a [`Problem`] that names the line. Work is
//! linear in the bytes read (and, for ranking, in candidates times query words).
//!
//! ```
//! use diacraft_help::{Block, Span, Target, parse};
//!
//! let src = "---\nid: demo\ntitle: Demo\nsummary: A demo.\nkeywords: demo\nsite: no\n---\n## Start\n\nSee [help](topic:use-help) and press [Back](key:Alt+Left).\n";
//! let parsed = parse(src).unwrap();
//! assert!(parsed.problems.is_empty());
//! assert!(matches!(parsed.topic.doc.blocks.first(), Some(Block::Heading { anchor, .. }) if anchor == "start"));
//! let links = parsed.topic.links();
//! assert!(matches!(links.first(), Some((_, Target::Topic { id, .. })) if id == "use-help"));
//! assert!(matches!(parsed.topic.doc.blocks.get(1), Some(Block::Para(t)) if matches!(t.spans.first(), Some(Span::Text(_)))));
//! ```
//!
//! The crate depends on `icu_normalizer` and `icu_properties` and nothing else, names no app, and has no TOML, no serde and no logging: the host decides what to do with the problems a read
//! reports (a checker fails on any; the app skips the row or topic and logs).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use std::fmt;

pub mod catalog;
pub mod chord;
pub mod fold;
pub mod header;
pub mod host;
pub mod index;
#[cfg(kani)]
mod kani_proofs;
pub mod md;
pub mod nav;
pub mod rank;
pub mod tables;
pub mod url;

mod block;
mod bundle;
mod embedded;
mod inline;

pub use bundle::{Bundle, Parts, from_parts};
pub use embedded::{embedded, embedded_topics};
pub use header::{Header, KeyLines, SiteFields};
pub use md::{Block, CodeLang, Doc, Item, List, Parsed, Span, Target, Text, Topic, parse};

// ---- the caps (design section 13.1). Only this file sets them; a later change comes with a counted test that shows why.
/// What a rule of the help format says is wrong. A [`Problem`] carries one, with the line it was found on.
    /// The topic is larger than [`MAX_TOPIC_BYTES`].
    TopicTooLarge,
    /// A line is longer than [`MAX_LINE_BYTES`].
    LineTooLong,
    /// The header is larger than [`MAX_HEADER_BYTES`].
    HeaderTooLarge,
    /// More than [`MAX_BLOCKS`] blocks.
    TooManyBlocks,
    /// More than [`MAX_SPANS`] spans in a run of text.
    TooManySpans,
    /// More than [`MAX_TOPICS`] topics, or the topics hold more than [`MAX_BUNDLE_BYTES`].
    /// A list nested more than [`MAX_LIST_DEPTH`] levels.
    /// A table wider than [`MAX_TABLE_COLUMNS`].
    TableTooWide,
    /// A table taller than [`MAX_TABLE_ROWS`].
    /// A link target longer than [`MAX_TARGET_BYTES`].
    /// A row longer than [`MAX_ROW_BYTES`].
    /// A description longer than [`MAX_DESCRIPTION_CHARS`], or missing.
    DescriptionLength,
    /// More than [`MAX_KEYWORDS`] keywords.
    /// A catalog larger than [`MAX_CATALOG_BYTES`].
