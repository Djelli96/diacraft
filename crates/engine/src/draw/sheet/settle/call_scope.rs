/// For as long as it lives, the call that settles an edit is running (`settle`, a commit, the routing of the connectors, a refit): **the outermost one of a call outside an edit gives the shapes
/// whose fields the pages it reaches may refresh their allowance, and none inside it does again** (an allowance given again by each commit inside the call was one for each of them, and not for the
pub(crate) struct CallScope;

impl CallScope {
    pub(crate) fn enter() -> CallScope {
        let depth = CALL_DEPTH.with(std::cell::Cell::get);
        if depth == 0 && EDIT.with(|edit| edit.borrow().is_none()) {
            OBSTACLE_STEPS.with(|left| left.set(MAX_WORK_PER_EDIT));
        }
        CALL_DEPTH.with(|d| d.set(depth.saturating_add(1)));
        CallScope
    }
}

impl Drop for CallScope {
    fn drop(&mut self) {
        CALL_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
    }
}

