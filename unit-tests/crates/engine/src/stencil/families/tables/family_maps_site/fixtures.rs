pub(in crate::stencil) fn width_handle(spec: &MasterSpec) -> Option<(u8, u8)> {
    let handle = extra_of(spec)?.handles.first()?;
    matches!(handle.tip, "Modify Road Width" | "Modify Metro Line Width").then_some((handle.xcon, handle.ycon))
}

