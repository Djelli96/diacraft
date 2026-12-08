//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each
//! master's M18, never a tracing.

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "pe-pipelines.major-pipeline" => "M 0 0.5 L 1 0.5",
        "pe-pipelines.major-pipeline-r" => "M 0 0.5 L 1 0.5",
        "pe-pipelines.major-pipeline-l" => "M 0 0.5 L 1 0.5",
        "pe-pipelines.minor-pipeline" => "M 0 0.5 L 1 0.5",
        "pe-pipelines.minor-pipeline-r" => "M 0 0.5 L 1 0.5",
        "pe-pipelines.minor-pipeline-l" => "M 0 0.5 L 1 0.5",
        _ => "",
    }
}
