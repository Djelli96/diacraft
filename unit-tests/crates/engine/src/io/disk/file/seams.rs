#[must_use]
pub fn saves_made() -> u64 {
    SAVES_MADE.with(std::cell::Cell::get)
}

/// Runs `work` with the draw.io writer held to `caps` in the calling thread, so that a test sees a save or an export refused by a cap (W-R12) without a drawing that passes
/// the writer's own. Test support: `#[doc(hidden)]`, and nothing in the engine calls it.
#[doc(hidden)]
pub fn with_drawio_caps<T>(caps: FileLimits, work: impl FnOnce() -> T) -> T {
    let before = DRAWIO_CAPS.with(|held| held.replace(Some(caps)));
    let out = work();
    DRAWIO_CAPS.with(|held| held.set(before));
    out
}

pub fn with_scene_limits<T>(limits: diacraft_scenejson::Limits, work: impl FnOnce() -> T) -> T {
    let before = SCENE_LIMITS.with(|held| held.replace(Some(limits)));
    let out = work();
    SCENE_LIMITS.with(|held| held.replace(before));
    out
}

