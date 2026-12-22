/// A paragraph element of the file: where it and its list item (when it is a list's) are.
#[derive(Clone, Copy, Debug)]
    /// Where the first soft page break that stands right before the paragraph, between it and the paragraph before it, begins (R10 item 1: the break is an anchor at
    /// the start of this paragraph, which stays with it while the plan keeps it): a paragraph put in before this one goes before the break.
impl ParaAt {
    /// What a paragraph that is not a list's is put beside: the outermost list this one is in, else this paragraph.
        self.list.unwrap_or((self.lead, self.end))
    }

    /// Where a paragraph goes that is put before this one's unit at the container's level: the unit's start, or the soft page break before it when it has one.
        self.brk.map_or(unit_lead, |brk| brk.min(unit_lead))
    }

    /// The unit that goes and comes with the paragraph: its list item when it is the item's only child, else the paragraph. `None` for a paragraph in an item that
    /// holds more (or a list header), which a save does not insert beside or take out.
        match self.item {
            None => Some((self.lead, self.end)),
            Some(item) if item.alone && !item.header => Some((item.lead, item.end)),
            Some(_) => None,
        }
    }
}

