
/// The units of a part that its `def` attributes name, **by name, one name for a sheet or a section** (the format's 3.19): a `same` takes the copy
    map: HashMap<String, AnyDef>,
    /// The names in the order they were given, for the names of a unit that is not read to be taken back.
    order: Vec<String>,
}
        self.map.get(name)
    }

    /// The fingerprint of the unit a name names.
        self.map.get(name).map(AnyDef::fp)
    }

    /// Gives `name` to a unit, if no unit of the part has it: whether it was given.
        if self.map.contains_key(&name) {
            return false;
        }
        self.order.push(name.clone());
        self.map.insert(name, def);
        true
    }

    /// Where the names are now, for [`Defs::rollback`].
        self.order.len()
    }

    /// Takes back the names given since `mark`: a unit that is not read gives none.
        while self.order.len() > mark {
            if let Some(name) = self.order.pop() {
                self.map.remove(&name);
            }
        }
    }
}

