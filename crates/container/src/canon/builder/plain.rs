        for seg in segs {
            match seg {
                Seg::Text(t) if drop_blank && is_blank(&t) => {}
                Seg::Text(t) => {
        }
        let mut c = match prebuilt {
            Some(names::Slot::Built(built)) => built,
            // A copy of a definition that is already there counts as that one.
            Some(names::Slot::Dropped) => {
        }
        // Not inside a paragraph, however deep: its content is text and marks, and an element in it is content. Listed anywhere, or under this parent.
        let mut gone = voids.iter().copied().peekable();
        let mut index = 0usize;
        items.retain(|_| {
            let leave = gone.peek() == Some(&index);
            if leave {
                gone.next();
            }
            index += 1;
            !leave
        });
        &mut self,
        segs: Vec<Seg<'a>>,
        parent: Parent<'r, 'a>,
        ctx: Ctx,
        depth: usize,
        items: &mut Vec<Item<'a>>,
        keyed: &mut Vec<KeyedEl<'a>>,
    ) -> Result<(), Refusal> {
        let has_child = segs.iter().any(|s| !matches!(s, Seg::Text(_)));
        let has_text = segs.iter().any(|s| matches!(s, Seg::Text(t) if !is_blank(t)));
        let exact = self.rules.exact_text.iter().any(|n| name.is(n));
