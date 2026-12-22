//! The catalogue's data held against: the keys, the identities, the units of a page and what a master of each size holds.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Units, catalog_of};
use crate::stencil::flowchart::FLOW_ACTIONS;
fn decision() -> &'static MasterSpec {
    let general: std::collections::BTreeSet<&str> = stencil::family_general::own_ids()
        .chain(stencil::family_business_visual::own_ids())
        .chain(stencil::family_network::own_ids())
        // The legend's parts have their two sizes (held by its family's tests).
        .chain(stencil::family_galleries::own_ids())
                && !stencil::family_maps_building::owns(m.id)
                && !stencil::family_maps_site::owns(m.id)
                && !stencil::family_maps_services::owns(m.id)
        .filter(|m| !stencil::family_engineering_process::has_us_size(m.id))
        .filter(|m| !stencil::family_drawing_aids::owns(m.id))
        stencil::family_general::own_ids().filter(|id| find_master(id).unwrap().has_unit_sizes()).collect();
    assert_eq!(variants, stencil::family_general::us_evidence(), "no master is given invented data");
#[test]
/// No compatibility with older DiaCraft before 1.0.0 (owner, 2026-12-05): a drawing's master under an identity only an older build wrote is no master of DiaCraft's.
