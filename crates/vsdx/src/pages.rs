//! What a drawing is given before it is written: the page names, the formulas, links and language cells that follow a renamed page, the rows of letters that the words of a shape use and the
//! whole text block of a shape.

mod filed;
pub(crate) mod follow;
pub(crate) mod hrefs;
pub(crate) mod names;
pub(crate) mod plain_languages;
pub(crate) mod text_blocks;
pub(crate) mod text_rows;

use diacraft_doc::Document;

/// The drawing `doc` as another program reads it aright: without the rows of letters that no words use ([`text_rows`]), and with the cells of a text block that the program reads as 0 where a shape
/// holds a part of one ([`text_blocks`]). `None` when no shape needs a change. `held` is the drawing the file reads as, for a save into it.
pub(crate) fn fit_for_readers(doc: &Document, held: Option<&Document>) -> Option<Document> {
    let used = text_rows::text_rows(doc, held);
    text_blocks::text_blocks(used.as_ref().unwrap_or(doc), held).or(used)
}
