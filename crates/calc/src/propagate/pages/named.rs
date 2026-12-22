
/// What the formulas of a sheet say of the pages they read: the listing's entry for the sheet (and what one formula says, for a cell).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Named {
    /// The pages the formulas name, each once, in the order met. Shared by the instances that inherit them from a master shape.
        self.names.is_empty() && !self.wild && !self.list.any() && !self.unpaged.any()
    }

    /// What the entry is charged, as accounted: its place and a quarter of one for each name.
        KEY_BYTES.saturating_add((self.names.len() as u64).saturating_mul(KEY_BYTES / 4))
    }

    /// What this says of the sheets no page holds that `gates` lets through.
        Named { unpaged: self.unpaged.and(gates), ..self }
    }

    /// What this and `other` say together.
        let mut names: Vec<Designator> = self.names.to_vec();
        let mut known: HashSet<&Designator> = self.names.iter().collect();
        for one in other.names.iter() {
            if known.insert(one) {
                names.push(one.clone());
            }
        }
        Named { names: names.into(), wild: self.wild || other.wild, list: self.list.or(other.list), unpaged: self.unpaged.or(other.unpaged) }
    }
}
