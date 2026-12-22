
/// The camera of a scene as its attributes say it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Camera {
impl Camera {
    /// The camera `attr` (a scene's attribute by its name as written) says: LibreOffice's own, on the z axis, where it says nothing. `None` for an attribute that is no triple.
    pub(crate) fn of(attr: &dyn Fn(&str) -> Option<String>) -> Option<Camera> {
        let triple_or = |name: &str, default: V3| match attr(name) {
            Some(text) => triple(&text),
            None => Some(default),
        };
        let vrp = match attr("dr3d:vrp") {
            Some(text) => Some(triple(&text)?),
            None => None,
        };
        Some(Camera {
            perspective: attr("dr3d:projection").is_none_or(|p| p.trim() != "parallel"),
            vrp,
            vpn: triple_or("dr3d:vpn", [0.0, 0.0, 1.0])?,
            vup: triple_or("dr3d:vup", [0.0, 1.0, 0.0])?,
        })
    }
}

