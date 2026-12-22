    /// Forgets every cell worked out (the memo of a `Live` evaluation), as after a change to the document.
    pub fn invalidate_memo(&mut self) {
        self.ctx.invalidate();
        self.ties.clear();
        self.glue.clear();
        self.row_names.clear();
        self.row_order.clear();
        self.scheme_groups.clear();
        self.document_language = std::cell::OnceCell::new();
        self.style_reach = None;
    }
    /// Whether the names of the pages changed: what `PAGENAME()` and `BKGPAGENAME()` read.
    pub fn changed_names(&self) -> bool {
        self.list.names
    }

    /// Whether the order of the pages, their count, which are backgrounds or which background a page shows changed: what `PAGENUMBER()`, `PAGECOUNT()` and `BKGPAGENAME()` read. A page that is only renamed
    /// changes none of them.
    pub fn changed_order(&self) -> bool {
        self.list.order
    }
