//! The window sends a [`Job`] (a page, a view of it and the limits to draw within) and later takes back a [`Done`]. The worker
//! thread owns the renderer, builds it there (the machine's font database is scanned on that thread, never on the UI's:
//! `Renderer::with_fonts(FontDb::system_and_bundled())`), draws only the newest job when several wait, and puts a panic in drawing
//! into the answer as an error instead of ending: the next job is drawn as if nothing had happened.
//!
//! **A newer request stops the job in progress.** The worker keeps the newest serial asked for in a shared counter, and hands each job a
//! [`Cancel`] on it: the renderer reads it between shapes and ends a frame that a newer request has made pointless, so the current view
//! never waits behind a picture nobody wants any more. **The pixels are made here too**: the worker turns a finished frame into the egui
//! image and counts its lit pixels, so the window's thread only uploads it.
//!
//! Where a thread cannot be had (the web) or a test wants the order of events to be fixed, the same drawer runs inline: the job is
//! drawn on the calling thread, at once, and the answer is waiting for the next [`RenderWorker::poll`].
//!
//! The shape, a thread that keeps only the newest job and a `Done` for each, follows VectorCraft's `render_worker.rs`
//! (`docs/provenance.md`); the drawer behind it, the panic net, the stop and the inline mode are written for this window.
use diacraft_render::{Cancel, Limits, Parallel, Rendered, Renderer, View, WorkedCache, default_threads};
/// The answer to a [`Job`].
    fn bare(serial: u64, took: Duration, result: Result<Rendered, String>) -> Done {
        Done { serial, took, result, image: None, lit: 0 }
    }
}

struct RendererDrawer {
    fn new(mut renderer: Renderer) -> RendererDrawer {
pub fn shared_drawer(fonts: SharedFonts) -> MakeDrawer {
    pub fn is_inline(&self) -> bool {
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    fn job(serial: u64) -> Job {
    /// The brief's case: a panic in drawing on the worker is an error in the answer, and the thread draws the next job.
    /// The review's case: a view that waited behind a job in progress for up to 1.5 s. The job in progress is told to stop the moment a
    /// newer one is asked for, and the newer one is drawn at once.
        let asked = Instant::now();
        // Not a measure of cost: the first job is stopped at once (it says so below), and a job that was not stopped runs its thirty seconds out,
        // which twenty seconds tells from a stop on a machine at load 50.
        assert!(asked.elapsed() < Duration::from_secs(20), "the first job did not run its thirty seconds out: {:?}", asked.elapsed());
        let mut worker =
            RenderWorker::spawn(egui::Context::default(), Box::new(move || Box::new(Counting { cleared: c, drawn: d }))).expect("a thread");
    /// What the review's item 9 counted: making the egui image of a picture of 24 million pixels (4,899 by 4,899) and counting its lit pixels,
    /// which now happens on the worker's thread and no longer on the window's. `cargo test -p diacraft-ui-egui --lib -- --ignored --nocapture`.
}
