#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub name: String,
    pub backend: Backend,
    pub device_type: DeviceType,
    /// Whether it can present to the window's surface (true when there is no surface to ask).
    pub presents: bool,
}

impl Candidate {
    /// The candidate `adapter` is, for the window's `surface`.
    pub fn of(adapter: &wgpu::Adapter, surface: Option<&wgpu::Surface<'_>>) -> Candidate {
        let info = adapter.get_info();
        Candidate {
            name: info.name,
            backend: info.backend,
            device_type: info.device_type,
            presents: surface.is_none_or(|s| adapter.is_surface_supported(s)),
        }
    }

    /// `Intel(R) UHD Graphics 630 (Metal, IntegratedGpu)`, for the log.
    pub fn label(&self) -> String {
        format!("{} ({:?}, {:?})", self.name.trim(), self.backend, self.device_type)
    }

