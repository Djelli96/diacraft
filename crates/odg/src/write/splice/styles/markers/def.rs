/// made from its name, so that a save that names one adds it when the file lacks it, and takes it out when no style names it after the save, by the same rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Def {
    Marker(Key),
}

impl Def {
    /// The definition's name (`draw:name`).
    pub(crate) fn name(&self) -> String {
        match self {
            Def::Marker(key) => key.name(),
            Def::Fx(fx) => fx.name(),
            Def::Dash(dash) => dash.name(),
        }
    }

    /// The definition of DiaCraft's own that a name is: a marker by its number and band, a gradient or a hatch by what its name spells, a dash by its pattern and cap form.
    pub(crate) fn of_name(name: &str) -> Option<Def> {
        key_of(name)
            .map(Def::Marker)
    }
}

/// The marker of DiaCraft's own that a name is, with the number and the band class it spells (0 for no suffix): the reader's rule.
pub(crate) fn key_of(name: &str) -> Option<Key> {
    parse_marker(name).map(|m| Key { number: m.number, band: m.band.unwrap_or(0) })
}

