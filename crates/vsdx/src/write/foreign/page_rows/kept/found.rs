}

impl<'k> Found<'k> {
    /// Looks at the attributes of an element whose frame is `frame`, and puts the relationship ids among them in `out`. → whether the node's caps are reached, which ends its walk.
        for (name, value) in pairs(attrs) {
            if !may_be_id(name) {
                continue;
            }
            if self.seen.len() >= MAX_IDS_PER_NODE || self.tries >= MAX_TRIES_PER_NODE {
                return true;
            }
            self.tries += 1;
            if is_rel_id(frame, name) && self.seen.insert(value) {
                out.push(KeptId { at: self.at, id: Arc::clone(value) });
            }
        }
        false
    }
