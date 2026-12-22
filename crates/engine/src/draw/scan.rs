//! One walk of a page for the commands that take many shape `ID`s: the clipboard commands and group and ungroup, and every command that finds the shapes it names
//! ([`find_named`] and [`Named`]: the format, arrange, move, delete, snap, Change Shape and callout commands among them).
use super::Problem;

// How many shapes the walks of this thread have visited, for the tests that hold a command to one walk of the page. Not kept outside tests.
#[cfg(test)]
thread_local! {
    pub(crate) static NODES_WALKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
/// of 30,000 shapes were 60 million visits). An `ID` not on the page is left out of the answer, and the walk then goes to the end of the page, no further than [`MAX_SHAPES_PER_PAGE`]
/// nodes. Nothing is walked for no `ID` (the page is not even looked for). The highest `ID` and the count of a [`Scan`] are not asked for here, so the walk does not go on for them.
pub(crate) fn find_named(doc: &Document, page: u32, wanted: &HashSet<u32>) -> Result<HashMap<u32, ShapeRef>, Problem> {
/// The shapes a command names, found in **one walk of the page** ([`find_named`]) and then taken one at a time in the caller's order: a loop that asked
/// `require_shape` for each `ID` walked the page from its top for each (4,096 names on a page of 30,000 shapes were 58 million visits). [`Named::require`] refuses a shape
/// that is not on the page in `require_shape`'s words, so the loop refuses the same `ID`, the first one named that is missing, as it did; a page that is not there is refused
/// by [`Named::of`] in the same words too, and for no `ID` nothing is walked and the page is not looked for, as no search was made.
pub(crate) struct Named {
    page: u32,
    found: HashMap<u32, ShapeRef>,
        walked = walked.saturating_add(1);
        #[cfg(test)]
        NODES_WALKED.with(|c| c.set(c.get() + 1));
/// all and not a search each (a guide that carries a thousand shapes made a thousand searches of the page).
/// The shapes of `shapes` (in document order, as [`named`] gives them) that are not inside another of them. A group that is moved, copied or
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        NODES_WALKED.with(|c| c.set(0));
        assert_eq!(NODES_WALKED.with(std::cell::Cell::get), 3);
        // An `ID` that is not there is left out, and the walk then goes to the end of the page.
        NODES_WALKED.with(|c| c.set(0));
        assert_eq!(NODES_WALKED.with(std::cell::Cell::get), 7, "every shape of the page");
        // No `ID` wanted: nothing is walked, and the page is not even looked for.
        NODES_WALKED.with(|c| c.set(0));
        assert!(find_named(&doc, 42, &HashSet::new()).unwrap().is_empty());
        assert_eq!(NODES_WALKED.with(std::cell::Cell::get), 0);
        NODES_WALKED.with(|c| c.set(0));
        let named = Named::of(&doc, 1, [5, 3, 5, 99]).unwrap();
        assert_eq!(NODES_WALKED.with(std::cell::Cell::get), 7, "one walk, to the end of the page for the `ID` that is not there");
        let (ours, theirs) = (named.require(99).unwrap_err(), super::super::require_shape(&doc, 1, 99).unwrap_err());
        let (ours, theirs) = (Named::of(&doc, 42, [1]).err().unwrap(), super::super::require_shape(&doc, 42, 1).unwrap_err());
        assert_eq!((ours.message, ours.bad_params), (theirs.message, theirs.bad_params));
        NODES_WALKED.with(|c| c.set(0));
        assert!(Named::of(&doc, 42, []).unwrap().get(1).is_none());
        assert_eq!(NODES_WALKED.with(std::cell::Cell::get), 0);
        NODES_WALKED.with(|c| c.set(0));
        assert!(NODES_WALKED.with(std::cell::Cell::get) <= 30_000, "one walk of the page");
}
