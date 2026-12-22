impl Slots {
    /// The stencil `id` is wanted now, unless it is already: asked for again, or fetched again after a failure.
        if matches!(self.slots.get(id), Some(Slot::Wanted | Slot::Fetching | Slot::Ready(_) | Slot::Bytes(_))) {
            return;
        }
        self.slots.insert(id, Slot::Wanted);
        self.queue.push_back(id);
    }
}

