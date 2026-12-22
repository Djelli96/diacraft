    /// Takes the stencil **file** `id` (`file-1`, ...) as `other` has it open, **the same model, shared and not read again**, under the id `other` gives it. A stencil of that id
    /// that is open here already is left as it is. → whether what is open here is what `other` has open: `false` where `other` has no stencil file of that id, this session holds another
    /// read under it, or no more stencils fit. The built-in stencils are not touched, and the ids this session gives later come after the one it took.
    pub(crate) fn share_file(&mut self, other: &OpenedStencils, id: &str) -> bool {
        let Some(theirs) = other.get(id).filter(|s| s.bundled.is_none()) else { return false };
        self.take_file(theirs)
    }

    /// [`OpenedStencils::share_file`] for a stencil file that is held by the caller: a session that is made for a drawing read from a file takes the stencils the window had open.
    pub(crate) fn take_file(&mut self, theirs: &Arc<OpenedStencil>) -> bool {
        if theirs.bundled.is_some() {
            return false;
        }
        let id = theirs.id.as_str();
        if let Some(mine) = self.get(id) {
            return Arc::ptr_eq(mine, theirs);
        }
        if self.room_for_one().is_err() || self.fits(&theirs.cost).is_err() {
            return false;
        }
        if let Some(number) = id.strip_prefix("file-").and_then(|n| n.parse::<u32>().ok()) {
            self.next = self.next.max(number);
        }
        self.items.push(Arc::clone(theirs));
        true
    }

