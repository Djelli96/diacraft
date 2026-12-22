/// What the families say of masters, by identity.
#[derive(Default)]
        let mut known = Known::default();
        for family in families {
            for (identity, catalog) in family.catalog {
                known.catalog.entry(*identity).or_insert(catalog);
            }
            let Some(finish) = family.finish else { continue };
            let own = family.stencils.iter().flat_map(|s| s.masters()).map(|m| m.identity);
            for identity in own.chain(family.catalog.iter().map(|(identity, _)| *identity)) {
                known.finishers.entry(identity).or_insert(finish);
            }
        }
        known
    }
}

