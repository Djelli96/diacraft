//! The turn of a 3-D scene, worked out as LibreOffice fits a scene into its box (the bullet on objects written again, item 5, and item 6's mirror; the owner's ruling Q38 (b),
//! 2026-12-06, "Same, without the stretch"). The splice writer (a scene of the file) and the model writer (a copy of one) both write a scene through [`turned_scene`].
//!
//! ODF gives `dr3d:scene` no `draw:transform`, so the turn goes into `dr3d:transform`, and LibreOffice maps the upright box of the projected scene onto the scene's `svg:x`, `svg:y`, `svg:width`
//! and `svg:height`, x and y each by its own scale. The writer therefore works the box out:
//!
//! * **One box for the whole scene**: each solid's own box ([`Solid`]) carried by its own terms and boxed again upright, all joined. Its eight corners are carried by the scene's terms (the
//!   file's and the mirrors), and projected ([`Axes::project`]: along z for a parallel scene; for a perspective one the eye is `dr3d:vrp` read in the camera's own axes).
//! * **The terms DiaCraft adds**, last and in this order: a stretch, when the frame is not in the scene's own proportions, and the turn about the line of sight. With the camera on the z axis
//!   they are `scale (<k> 1 1)` and `rotatez (<degrees>)`; with another one, the `matrix` of the same map about the line through the eye.
//! * **The box** is the upright box of the carried corners (what LibreOffice fits), in the scale that gives the frame's height, placed so that the middle of the unturned picture, turned, falls
//!   on the frame's middle.
//!
//! Where the fit is not predicted ([`Unfit`]), the turn term is written in the upright box of the turned frame ([`upright_box`]), and the save says so.

use crate::read::units::{HUNDREDTHS_PER_INCH, length};

type V3 = [f64; 3];
const MOST_SOLIDS: usize = 4096;
const MOST_NUMBERS: usize = 100_000;
const MOST_SEGMENTS: usize = 720;
/// What is left of [`MOST_WORK`].
struct Budget(usize);
    fn take(&mut self, n: usize) -> Result<(), Unfit> {
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

struct Map {
    m: [[f64; 3]; 3],
    t: V3,
}
impl Map {
    fn apply(&self, p: V3) -> V3 {
    fn then(&self, next: &Map) -> Map {
    fn about(m: [[f64; 3]; 3], at: V3) -> Map {
// ---- the camera -----------------------------------------------------------------------------------------------------------------------------------------------
    perspective: bool,
    vrp: Option<V3>,
    vpn: V3,
    vup: V3,
}
struct Axes {
    fn of(camera: &Camera) -> Option<Axes> {
    fn project(&self, p: V3) -> Option<(f64, f64)> {
    fn turn_term(&self, angle: f64) -> String {
        if self.on_z() { format!("rotatez ({})", fmt(super::own::wrap_turn(angle).to_degrees())) } else { matrix_text(&self.turn_map(angle)) }
    fn stretch_term(&self, k: f64) -> String {
    fn mirror_term(&self, axis: usize) -> String {
// ---- the solids -----------------------------------------------------------------------------------------------------------------------------------------------
    lo: V3,
    hi: V3,
    map: Map,
}
    fn world_box(&self) -> Option<(V3, V3)> {
struct SolidStyle {
    depth: f64,
    end_angle: f64,
    segments: usize,
    back_scale: f64,
enum PathToken {
    Cmd(char),
    Num(f64),
}

struct PathWalk {
    out: Vec<(f64, f64)>,
    cur: (f64, f64),
    start: (f64, f64),
    fn segment(&mut self, c: char, args: &[f64]) {
    camera: Camera,
    solids: Result<Vec<Solid>, Unfit>,
    /// The work reading the solids cost: the writer charges it to its own budget.
    work: usize,
    super::own::wrap_turn(turn).abs() <= NO_TURN
mod tests {
    use std::sync::Arc;

    use diacraft_doc::{Placed, RawAttrs};

    use super::*;

    fn element(name: &str, attrs: &[(&str, &str)]) -> Placed {
    const TRIANGLE: &str = "M0 0 L0 2000 3000 2000 Z";

    fn scene_in(attrs: &[(&str, &str)], solids: Vec<Placed>, styles: &[KeptStyle]) -> SceneIn {
    fn assert_near(got: f64, want: f64, tolerance: f64, what: &str) {
    fn run(scene: &SceneIn, held: &str, frame_in: (f64, f64, f64, f64), degrees: f64, toggled: (bool, bool)) -> Turned {
        let props = RawElement {
            name: Arc::from("style:graphic-properties"),
            attrs: RawAttrs::from_pairs([("dr3d:back-scale", "50%")]),
            children: Vec::new(),
        };
}
