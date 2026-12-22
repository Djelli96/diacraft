pub(in crate::stencil) fn tables_of(spec: &MasterSpec) -> Option<(spec::Look, spec::Kind)> {
    org_of(spec).map(|org| (org.look, org.kind))
}

