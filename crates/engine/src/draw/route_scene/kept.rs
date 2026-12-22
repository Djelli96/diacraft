//! The scenes a session keeps: one for each page it has routed on, entered for the time of an edit (as `calc_index` keeps the readers of the page's cells).
//!
//! The commands make their routings deep in `draw`, where a document is held and no session, so the session **enters its scenes for the time an edit runs** ([`InUse`], taken by
//! `Session::edit_if` around the command's closure and the refit that follows), and [`with_scene`] gives routing the scene of the page of the session that is
//! editing, and with none (a call outside an edit, a document no session holds) it makes a scene for the call. **A scene the edit makes is first read from the drawing the edit
//! began with** ([`InUse::based`]), so that what the edit moved is reported to the end of the edit ([`Scene::take_pending`]).
//!
//! **Nothing depends on a kept scene being right.** [`Scene::put_right`] makes it the document's by pointer whatever happened between: an undo, a redo, a command that failed and was put
//! back, a file opened over the drawing. The session also puts the scenes right where it puts another document back (`Session::step_history`, `restore` and an edit that came to nothing:
//! [`KeptScenes::sync`]), so that the edit after it is not told that a shape an undo moved back "came to cross" a connector. **What a scene holds is counted**: [`KeptScenes::held_bytes`] is in
//! the session's hold on the process's ledger, the scenes of the pages used longest ago are let go when they hold more than [`MAX_KEPT_BYTES`] (the scene in use never is), and all of them are let go
//! when the drawing is replaced. A scene that was being put right when a panic unwound is let go too: what it holds is not trusted.
/// About the most bytes the scenes of a session hold in all, by [`Scene::held_bytes`]: checked after each use, past it the page used longest ago is let go. A scene at the caps is about
pub(crate) struct KeptScenes(Arc<Mutex<Kept>>);

    /// What the scenes are charged, as accounted ([`Scene::held_bytes`]).
