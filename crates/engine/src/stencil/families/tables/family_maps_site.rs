
mod finish;
mod looks;
mod spec;
mod tables;

use diacraft_doc::Shape;

    stencils: &tables::STENCILS,
    stencil_names: &tables::STENCIL_NAMES,
    stencil_aliases: &tables::STENCIL_TITLES,
    master_names: &tables::NAMES,
    series: &tables::SERIES,
    catalog: &tables::CATALOG,
    aliases: &tables::ALIASES,
    keywords: tables::words,
    finish: Some(finish_master),
    ..Family::EMPTY
};

/// The finisher's facts of a master of this family, by its identity (the table is in the order of the identities).
fn extra_of(spec: &MasterSpec) -> Option<&'static spec::Extra> {
    let table = &tables::EXTRAS;
    table.binary_search_by_key(&spec.identity, |e| e.identity).ok().and_then(|at| table.get(at))
}

    extra_of(spec).map_or(&[], |extra| extra.page)
}

/// Whether a drop of the one-dimensional master `spec` holds a solid fill (the rule): a body its spec records filled, which its look draws (a smart road's band, a transfer
/// station's rings, a junction number's square).
    extra_of(spec).is_some_and(|extra| extra.writes.iter().any(|w| w.section.is_empty() && w.cell == "FillPattern" && w.formula == "1"))
}

/// The finisher of the family: what a master's shape holds besides the generic build ([`finish`]). Any other family's master is left as it is.
fn finish_master(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some(extra) = extra_of(spec) {
        finish::finish(spec, extra, units, shape);
    }
}

