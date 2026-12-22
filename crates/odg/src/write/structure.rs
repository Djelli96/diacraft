//! The pages of the drawing as a save finds them against the file: which page of the model is which page of the file, which pages the model added, took
//! away or put in another order, and which it renamed.
//!
//! **Identity.** A page of the model is a page of the file by its `ID`, which the index records for each entry it holds ([`crate::PageShapes::page_id`]): the engine
//! adds a page under the highest `ID` plus one, a page that is deleted or moved keeps the `ID`s of the others, and a rename leaves it. When the model's `ID`s are
//! the index's, in the index's order, **nothing structural happened** and the pages are matched by place, as every save did before this one. Otherwise each page
//! of the model is looked up among the index's by `ID`; a page it does not hold is new, and an entry of the index no page of the model has is taken away. A model
//! or an index with an `ID` twice cannot be matched, and a save of a drawing whose pages changed is refused in words (the document file can give two pages one
//! `ID`; a drawing that is not edited is saved as it is).
//!
//! **Order.** A file reads its pages first and its background pages after them (`read::pages::assemble`), and every position the writer keeps (the index, the
//! document file's page entries, the checks of the bytes made) is a position in the file as read. So the writer works with the model in that order ([`file_order`]): the pages that are not
//! backgrounds, then the background pages in the model's order, which is the order the file has them. A background page is a master page that holds shapes; the master pages are the plan of
//! `backgrounds.rs`.
//!
//! **What a save then does** (`pages.rs`, `backgrounds.rs`, `mod.rs`): a page taken away is taken out with its shapes, the styles and the package files only they named (the
//! shapes' own rules; its master page and layout stay, a project rule against R13), a page of the model that the file lacks is written as a new element with new shapes, a page put in another place is moved with the edits
//! made inside it, and a page under another name has its `draw:name` written. A name is written when the name the file would read the page under, its own
//! `draw:name` or, when it has none, `Page-` and its place from 1, is not the model's: so a page without a name that moves is given the name it had.
use super::attrs::TagEdit;
use super::compare::PageDiff;
use super::emit::Pfx;
use super::frame::Editor;
use super::scan::{PartKind, ScanPage};
use super::{PageOutputs, PartCtx, WriteError, WriteWork};
use crate::read::names::Ns;

    /// The places of the pages of the model (in the model) whose name is not the one the file has for them.
    #[cfg(test)]

    // The pages of the model are the index's, in its order: matched by place.
    let by_place = n == held.pages() && doc.pages.iter().enumerate().all(|(at, p)| held.page(at).and_then(|e| e.page_id()) == Some(p.id));
    let mut matched: Vec<Option<usize>> = if by_place {
    // A page of the model that has the `ID` of a page of the file but not its markup is not that page: the engine gives a page added after the last page was taken away the
    // `ID` the last had, and a model of another file has other pages under the same `ID`s. The file's is taken away and the model's is added, which writes the page the model
    // has (and refuses one that holds markup, as every page added is). A flat drawing keeps the pages it has: a change of their own fields is refused as it was.
            if !super::compare::same_page_markup(page, was) {
                *slot = None;
                replaced = true;
            }
        }
    }
    // What each entry of the file is: its place among the elements, from the sources the two indexes agree on.
    // The file's elements the model has no page for: those of the entries nothing matched.
    // The elements the model keeps stand in the order the file has them, or move.
    st.reordered = kept_places.windows(2).any(|w| w.first() >= w.get(1));
    // A page under another name than the file's: the model's name against the name **the file reads the page under** (`base`, the file read just now), and not against
    // the name of the page as an earlier save had the model (`PageShapes::saved`): a save that only renamed the page leaves that page as it was, with the name it had
    // before, so the rename back to it would be taken for no change, and a page saved again after a rename would be said to be renamed.
    // A drawing keeps a page that is not a background: a file with none has no page for the reader to find, and none to put a page by.
pub(super) fn ordinals(st: &Structure, elements: usize) -> Result<Vec<usize>, WriteError> {
pub(super) fn apply(
    // The pages taken away, with everything inside them: the styles and the files only they named go by the shapes' rules.
    // The pages of the model that are not backgrounds, with the element each is.
    let stay: HashSet<usize> = super::plan::longest_run(&old).into_iter().collect();
    // The white space the file puts before a page, which a new page is given too.
    let indent: String = scan_pages
        .to_owned();
    // The pages the model added, by their place in the model: found once, and each page one look.
    let added: HashMap<usize, &PageDiff> = ctx.added.iter().map(|d| (d.page_at, *d)).collect();
                new_page(ed, out, drawing_scope, ctx, ord_map, &added, &indent, to, at, model)?;
#[allow(clippy::too_many_arguments)]
fn new_page(
    ed: &mut Editor<'_, '_>,
    out: &mut PageOutputs,
    drawing_scope: Option<u32>,
    ctx: &PartCtx<'_>,
    ord_map: &[usize],
    added: &HashMap<usize, &PageDiff>,
    indent: &str,
    to: usize,
    at: usize,
    model: &Page,
) -> Result<(), WriteError> {
        Some(edit) => super::comments::prepare(ed, &scan, scope, diff, edit, true)?,
        None => super::comments::Block::default(),
        ed.splicer.insert(to, format!("{tag}{}>", super::splice::merged_declarations(&pfx.declare, &block.declare)));
        let (places, total) = super::comments::places_after(edit);
mod tests {
}
