/// What the formulas a sheet reads of the pages, put together: each name once, in the order met.
#[derive(Default)]
    names: Vec<Designator>,
    known: HashSet<Designator>,
    wild: bool,
    list: ListReads,
    unpaged: Unpaged,
}

impl Gather {
        for d in one.names.iter() {
            if self.known.insert(d.clone()) {
                self.names.push(d.clone());
            }
        }
        self.wild |= one.wild;
        self.list = self.list.or(one.list);
        self.unpaged = self.unpaged.or(one.unpaged);
    }

        Named { names: self.names.into(), wild: self.wild, list: self.list, unpaged: self.unpaged }
    }
}

