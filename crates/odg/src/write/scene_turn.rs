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

use diacraft_doc::{KeptStyle, Passthrough, RawElement, RawNode};

use crate::read::units::{HUNDREDTHS_PER_INCH, length};

type V3 = [f64; 3];

/// The most terms of a `dr3d:transform` read, solids of a scene, numbers of a path and segments of a lathe.
const MOST_TERMS: usize = 256;
const MOST_SOLIDS: usize = 4096;
const MOST_NUMBERS: usize = 100_000;
const MOST_SEGMENTS: usize = 720;
/// The most work the solids of one scene may cost to read: the bytes of every path and the points carried round every lathe, summed over the solids (a scene past it is not predicted).
const MOST_WORK: usize = 2_000_000;

/// What is left of [`MOST_WORK`].
struct Budget(usize);

impl Budget {
    /// Takes `n` of the work, or says the scene costs too much.
    fn take(&mut self, n: usize) -> Result<(), Unfit> {
        self.0 = self.0.checked_sub(n).ok_or(Unfit::Unreadable)?;
        Ok(())
    }
}
/// The stretch is left out when the frame's proportions are the scene's within this.
const NO_STRETCH: f64 = 1e-4;
/// A turn smaller than this is no turn.
const NO_TURN: f64 = 1e-9;
/// Two unit vectors that differ by less than this are the same.
const SAME: f64 = 1e-9;

/// Why a scene's fit is not predicted: the save writes (a)'s box and says so ([`crate::SaveNote::SceneTurnApproximate`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unfit {
    /// A perspective scene with no `dr3d:vrp`: LibreOffice places a camera of its own.
    NoVrp,
    /// An extrusion whose `dr3d:back-scale` is not 100%.
    BackScale,
    /// A `dr3d:scene` inside the scene.
    Nested,
    /// A solid, a term or an outline the writer cannot read.
    Unreadable,
}

// ---- vectors and maps ---------------------------------------------------------------------------------------------------------------------------------------

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn along(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn plus(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn minus(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn unit(a: V3) -> Option<V3> {
    let l = dot(a, a).sqrt();
    (l.is_finite() && l > 1e-12).then(|| along(a, 1.0 / l))
}

fn close(a: V3, b: V3) -> bool {
    a.iter().zip(b).all(|(p, q)| (p - q).abs() <= SAME)
}

/// A map of space: a linear part (row by column) and a translation.
#[derive(Clone, Copy, Debug)]
struct Map {
    m: [[f64; 3]; 3],
    t: V3,
}

const IDENTITY: Map = Map { m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], t: [0.0; 3] };

impl Map {
    fn apply(&self, p: V3) -> V3 {
        let [a, b, c] = self.m;
        plus([dot(a, p), dot(b, p), dot(c, p)], self.t)
    }

    /// The map that does `self` first and `next` after it.
    fn then(&self, next: &Map) -> Map {
        let mut m = [[0.0; 3]; 3];
        for (r, row) in m.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                *cell = (0..3).map(|k| next.m[r][k] * self.m[k][c]).sum();
            }
        }
        Map { m, t: next.apply(self.t) }
    }

    /// The map `p -> linear (p - at) + at`: the linear map `m` about the point `at`.
    fn about(m: [[f64; 3]; 3], at: V3) -> Map {
        let linear = Map { m, t: [0.0; 3] };
        Map { m, t: minus(at, linear.apply(at)) }
    }
}

// ---- the terms of a dr3d:transform ----------------------------------------------------------------------------------------------------------------------------

/// A term of a `dr3d:transform`: its name and its numbers (a length in hundredths of a millimetre, an angle in degrees).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Term {
    name: String,
    args: Vec<f64>,
}

/// A number of a term or a triple: a length with a unit is read in hundredths of a millimetre, as a plain number is (`translate (4000 0 0)` drew as `translate (4cm 0cm 0cm)`).
fn number(token: &str) -> Option<f64> {
    let value = match length(token) {
        Some(l) => l.inches * HUNDREDTHS_PER_INCH,
        None => token.parse::<f64>().ok()?,
    };
    value.is_finite().then_some(value)
}

fn is_gap(c: char) -> bool {
    c.is_ascii_whitespace() || c == ','
}

/// The terms of a `dr3d:transform`, in order. `None` for a text that is no list of terms.
pub(crate) fn parse_terms(text: &str) -> Option<Vec<Term>> {
    let mut out = Vec::new();
    let mut rest = text.trim_start_matches(is_gap);
    while !rest.is_empty() {
        if out.len() >= MOST_TERMS {
            return None;
        }
        let (name, after) = rest.split_once('(')?;
        let (inside, tail) = after.split_once(')')?;
        let args = inside.split(is_gap).filter(|a| !a.is_empty()).map(number).collect::<Option<Vec<f64>>>()?;
        out.push(Term { name: name.trim().to_owned(), args });
        rest = tail.trim_start_matches(is_gap);
    }
    Some(out)
}

/// Where each term of a list starts and ends, in order. `None` for a text that is no list of terms.
fn spans_of(text: &str) -> Option<Vec<(usize, usize)>> {
    let mut out = Vec::new();
    let mut at = 0usize;
    loop {
        let rest = text.get(at..)?;
        at += rest.len() - rest.trim_start_matches(is_gap).len();
        let rest = text.get(at..)?;
        if rest.is_empty() {
            return Some(out);
        }
        if out.len() >= MOST_TERMS {
            return None;
        }
        let end = at + rest.find(')')? + 1;
        out.push((at, end));
        at = end;
    }
}

/// Whether two terms say the same (the numbers within 1E-6).
fn same_term(a: &str, b: &str) -> bool {
    match (parse_terms(a).as_deref(), parse_terms(b).as_deref()) {
        (Some([x]), Some([y])) => x.name == y.name && x.args.len() == y.args.len() && x.args.iter().zip(&y.args).all(|(p, q)| (p - q).abs() <= 1e-6),
        _ => false,
    }
}

fn turn_about(axis: usize, degrees: f64) -> Map {
    let (s, c) = degrees.to_radians().sin_cos();
    let m = match axis {
        0 => [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
        1 => [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
        _ => [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
    };
    Map { m, t: [0.0; 3] }
}

/// The map a term does. `None` for a term this module does not read (a skew).
fn term_map(term: &Term) -> Option<Map> {
    Some(match (term.name.as_str(), term.args.as_slice()) {
        ("rotatex", [a]) => turn_about(0, *a),
        ("rotatey", [a]) => turn_about(1, *a),
        ("rotatez", [a]) => turn_about(2, *a),
        ("scale", [x, y, z]) => Map { m: [[*x, 0.0, 0.0], [0.0, *y, 0.0], [0.0, 0.0, *z]], t: [0.0; 3] },
        ("translate", [x, y, z]) => Map { t: [*x, *y, *z], ..IDENTITY },
        ("matrix", a) if a.len() == 12 => {
            // Twelve numbers: three columns of the linear part, then the translation.
            let at = |r: usize, c: usize| a.get(c * 3 + r).copied().unwrap_or(0.0);
            Map {
                m: [[at(0, 0), at(0, 1), at(0, 2)], [at(1, 0), at(1, 1), at(1, 2)], [at(2, 0), at(2, 1), at(2, 2)]],
                t: [a.get(9).copied().unwrap_or(0.0), a.get(10).copied().unwrap_or(0.0), a.get(11).copied().unwrap_or(0.0)],
            }
        }
        _ => return None,
    })
}

/// The map of a whole list, its terms acting first to last.
fn list_map(terms: &[Term]) -> Option<Map> {
    terms.iter().try_fold(IDENTITY, |acc, term| Some(acc.then(&term_map(term)?)))
}

/// A number as at most ten decimals, with no `-0`.
fn fmt(x: f64) -> String {
    let s = format!("{x:.10}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-0" || s == "-" { "0".to_owned() } else { s.to_owned() }
}

fn length_text(units: f64) -> String {
    if units.abs() <= 1e-9 { "0".to_owned() } else { format!("{}cm", fmt(units / 1000.0)) }
}

/// The `matrix` term of a map: its twelve numbers, the linear part by columns and then the translation in cm.
fn matrix_text(map: &Map) -> String {
    let mut numbers: Vec<String> = Vec::with_capacity(12);
    for c in 0..3 {
        numbers.extend(map.m.iter().map(|row| fmt(row[c])));
    }
    numbers.extend(map.t.iter().map(|t| length_text(*t)));
    format!("matrix ({})", numbers.join(" "))
}

// ---- the camera -----------------------------------------------------------------------------------------------------------------------------------------------

/// The camera of a scene as its attributes say it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Camera {
    perspective: bool,
    vrp: Option<V3>,
    vpn: V3,
    vup: V3,
}

/// `(x y z)`.
fn triple(text: &str) -> Option<V3> {
    let inside = text.trim().strip_prefix('(')?.strip_suffix(')')?;
    let numbers = inside.split(is_gap).filter(|a| !a.is_empty()).map(number).collect::<Option<Vec<f64>>>()?;
    <V3>::try_from(numbers).ok()
}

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

/// The camera's axes: `n` towards the viewer, `u` across the picture and `v` up it, and the eye (`dr3d:vrp` read in those axes).
#[derive(Clone, Copy, Debug)]
struct Axes {
    n: V3,
    u: V3,
    v: V3,
    eye: V3,
    parallel: bool,
}

impl Axes {
    /// The axes of a camera. A parallel scene is projected along the z axis, whatever `dr3d:vpn` and `dr3d:vup` say. `None` for vectors that give no axis.
    fn of(camera: &Camera) -> Option<Axes> {
        if !camera.perspective {
            return Some(Axes { n: [0.0, 0.0, 1.0], u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0], eye: [0.0; 3], parallel: true });
        }
        let n = unit(camera.vpn)?;
        let u = unit(cross(camera.vup, n))?;
        let v = cross(n, u);
        let vrp = camera.vrp.unwrap_or([0.0; 3]);
        let eye = plus(plus(along(u, vrp[0]), along(v, vrp[1])), along(n, vrp[2]));
        Some(Axes { n, u, v, eye, parallel: false })
    }

    /// Whether the line of sight is the z axis and the picture's axes are x and y: the camera LibreOffice gives a scene it makes, and any parallel one.
    fn on_z(&self) -> bool {
        self.parallel
            || (close(self.n, [0.0, 0.0, 1.0])
                && close(self.u, [1.0, 0.0, 0.0])
                && close(self.v, [0.0, 1.0, 0.0])
                && self.eye[0].abs() <= 1e-6
                && self.eye[1].abs() <= 1e-6)
    }

    /// The picture of a point: its u and v over its depth along the line of sight (along z for a parallel scene). `None` for a point at or behind the eye.
    fn project(&self, p: V3) -> Option<(f64, f64)> {
        if self.parallel {
            return Some((p[0], p[1]));
        }
        let rel = minus(p, self.eye);
        let depth = -dot(rel, self.n);
        (depth > 1e-9).then(|| (dot(rel, self.u) / depth, dot(rel, self.v) / depth))
    }

    /// The turn by `angle` (radians, counterclockwise as the viewer sees) about the line of sight through the eye (Rodrigues' formula).
    fn turn_map(&self, angle: f64) -> Map {
        let (s, c) = angle.sin_cos();
        let n = self.n;
        let cross_of = [[0.0, -n[2], n[1]], [n[2], 0.0, -n[0]], [-n[1], n[0], 0.0]];
        let mut m = [[0.0; 3]; 3];
        for (r, row) in m.iter_mut().enumerate() {
            for (col, cell) in row.iter_mut().enumerate() {
                *cell = (if r == col { c } else { 0.0 }) + s * cross_of[r][col] + (1.0 - c) * n[r] * n[col];
            }
        }
        Map::about(m, self.eye)
    }

    /// The scale by `k` along the picture's x axis about the line of sight.
    fn stretch_map(&self, k: f64) -> Map {
        let mut m = [[0.0; 3]; 3];
        for (r, row) in m.iter_mut().enumerate() {
            for (col, cell) in row.iter_mut().enumerate() {
                *cell = (if r == col { 1.0 } else { 0.0 }) + (k - 1.0) * self.u[r] * self.u[col];
            }
        }
        Map::about(m, self.eye)
    }

    /// The reflection across the plane through the eye that is normal to `w`.
    fn mirror_map(&self, w: V3) -> Map {
        let mut m = [[0.0; 3]; 3];
        for (r, row) in m.iter_mut().enumerate() {
            for (col, cell) in row.iter_mut().enumerate() {
                *cell = (if r == col { 1.0 } else { 0.0 }) - 2.0 * w[r] * w[col];
            }
        }
        Map::about(m, self.eye)
    }

    /// The term that turns a scene by `angle`: `rotatez (<degrees>)` for the camera on the z axis, else the `matrix` of the turn.
    fn turn_term(&self, angle: f64) -> String {
        if self.on_z() { format!("rotatez ({})", fmt(super::own::wrap_turn(angle).to_degrees())) } else { matrix_text(&self.turn_map(angle)) }
    }

    /// The term that stretches a scene by `k` along the picture's x axis.
    fn stretch_term(&self, k: f64) -> String {
        if self.on_z() { format!("scale ({} 1 1)", fmt(k)) } else { matrix_text(&self.stretch_map(k)) }
    }

    /// The term that mirrors a scene across the picture's x axis (`axis` 0) or its y axis (1).
    fn mirror_term(&self, axis: usize) -> String {
        if self.on_z() {
            return if axis == 0 { "scale (-1 1 1)" } else { "scale (1 -1 1)" }.to_owned();
        }
        matrix_text(&self.mirror_map(if axis == 0 { self.u } else { self.v }))
    }
}

// ---- the solids -----------------------------------------------------------------------------------------------------------------------------------------------

/// A solid of the scene: its own box (hundredths of a millimetre) and the map of its own terms.
#[derive(Clone, Debug)]
pub(crate) struct Solid {
    lo: V3,
    hi: V3,
    map: Map,
}

fn corners(lo: V3, hi: V3) -> [V3; 8] {
    let pick = |upper: bool, axis: usize| if upper { hi[axis] } else { lo[axis] };
    let mut out = [[0.0; 3]; 8];
    for (i, corner) in out.iter_mut().enumerate() {
        *corner = [pick(i & 1 != 0, 0), pick(i & 2 != 0, 1), pick(i & 4 != 0, 2)];
    }
    out
}

fn extent3(points: impl Iterator<Item = V3>) -> Option<(V3, V3)> {
    let mut found: Option<(V3, V3)> = None;
    for p in points {
        let (lo, hi) = found.get_or_insert((p, p));
        for ((l, h), v) in lo.iter_mut().zip(hi.iter_mut()).zip(p) {
            *l = l.min(v);
            *h = h.max(v);
        }
    }
    found
}

fn extent2(points: &[(f64, f64)]) -> ((f64, f64), (f64, f64)) {
    let (mut lo, mut hi) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
    for p in points {
        lo = (lo.0.min(p.0), lo.1.min(p.1));
        hi = (hi.0.max(p.0), hi.1.max(p.1));
    }
    (lo, hi)
}

impl Solid {
    /// The solid's own box carried by its own terms and boxed again upright.
    fn world_box(&self) -> Option<(V3, V3)> {
        extent3(corners(self.lo, self.hi).into_iter().map(|c| self.map.apply(c)))
    }
}

/// What a solid's style says that the fit needs (`dr3d:depth`, `dr3d:end-angle`, `dr3d:horizontal-segments`, `dr3d:back-scale`), with LibreOffice's defaults.
#[derive(Clone, Copy, Debug)]
struct SolidStyle {
    depth: f64,
    end_angle: f64,
    segments: usize,
    back_scale: f64,
}

impl Default for SolidStyle {
    fn default() -> SolidStyle {
        SolidStyle { depth: 1000.0, end_angle: 360.0, segments: 24, back_scale: 100.0 }
    }
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

/// The attribute of an element by its local name.
fn attr_local<'a>(el: &'a RawElement, name: &str) -> Option<&'a str> {
    el.attrs.iter().find(|(n, _)| local(n) == name).map(|(_, v)| v)
}

/// The style of a solid: the graphic style `name` the document kept, whose properties are read; the defaults for a name nothing kept.
fn solid_style(styles: &[KeptStyle], name: Option<&str>) -> SolidStyle {
    let mut style = SolidStyle::default();
    let Some(name) = name else { return style };
    let found = styles.iter().find(|s| &*s.name == name && s.family.ends_with(":graphic"));
    let props = found.and_then(|s| {
        s.element.children.iter().find_map(|node| match node {
            RawNode::Element(el) if local(&el.name) == "graphic-properties" => Some(el),
            _ => None,
        })
    });
    let Some(props) = props else { return style };
    if let Some(depth) = attr_local(props, "depth").and_then(number) {
        style.depth = depth;
    }
    if let Some(angle) = attr_local(props, "end-angle").and_then(|a| a.trim().parse::<f64>().ok()).filter(|a| a.is_finite()) {
        style.end_angle = angle;
    }
    if let Some(segments) = attr_local(props, "horizontal-segments").and_then(|a| a.trim().parse::<usize>().ok()) {
        style.segments = segments;
    }
    if let Some(scale) = attr_local(props, "back-scale").and_then(|a| a.trim().trim_end_matches('%').parse::<f64>().ok()) {
        style.back_scale = scale;
    }
    style
}

enum PathToken {
    Cmd(char),
    Num(f64),
}

/// The numbers and the commands of an SVG path.
fn path_tokens(d: &str) -> Option<Vec<PathToken>> {
    let bytes = d.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let c = char::from(*bytes.get(i)?);
        if is_gap(c) {
            i += 1;
        } else if c.is_ascii_alphabetic() {
            out.push(PathToken::Cmd(c));
            i += 1;
        } else {
            let start = i;
            let digits = |at: &mut usize| {
                while bytes.get(*at).is_some_and(|b| b.is_ascii_digit() || *b == b'.') {
                    *at += 1;
                }
            };
            if matches!(c, '+' | '-') {
                i += 1;
            }
            digits(&mut i);
            if matches!(bytes.get(i), Some(b'e' | b'E')) {
                i += 1;
                if matches!(bytes.get(i), Some(b'+' | b'-')) {
                    i += 1;
                }
                digits(&mut i);
            }
            let value = d.get(start..i)?.parse::<f64>().ok().filter(|v| v.is_finite())?;
            out.push(PathToken::Num(value));
        }
        if out.len() > MOST_NUMBERS {
            return None;
        }
    }
    Some(out)
}

/// The values of a cubic Bezier (one axis) where its derivative is 0, inside (0, 1).
fn bezier_turns(p: [f64; 4]) -> Vec<f64> {
    let a = -p[0] + 3.0 * p[1] - 3.0 * p[2] + p[3];
    let b = 2.0 * (p[0] - 2.0 * p[1] + p[2]);
    let c = p[1] - p[0];
    let mut roots = Vec::new();
    if a.abs() < 1e-12 {
        if b.abs() > 1e-12 {
            roots.push(-c / b);
        }
    } else {
        let disc = b * b - 4.0 * a * c;
        if disc >= 0.0 {
            let root = disc.sqrt();
            roots.push((-b + root) / (2.0 * a));
            roots.push((-b - root) / (2.0 * a));
        }
    }
    roots.into_iter().filter(|t| *t > 0.0 && *t < 1.0).collect()
}

fn cubic_at(p: [(f64, f64); 4], t: f64) -> (f64, f64) {
    let u = 1.0 - t;
    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    (p.iter().zip(w).map(|(q, k)| q.0 * k).sum(), p.iter().zip(w).map(|(q, k)| q.1 * k).sum())
}

/// A cubic curve's true extent: its end and the points where its x or y turns.
fn cubic_points(p: [(f64, f64); 4], out: &mut Vec<(f64, f64)>) {
    for t in bezier_turns(p.map(|q| q.0)).into_iter().chain(bezier_turns(p.map(|q| q.1))) {
        out.push(cubic_at(p, t));
    }
    out.push(p[3]);
}

/// A quadratic curve's true extent, as the cubic that has the same shape.
fn quad_points(p: [(f64, f64); 3], out: &mut Vec<(f64, f64)>) {
    let lift = |a: (f64, f64), b: (f64, f64)| (a.0 + 2.0 / 3.0 * (b.0 - a.0), a.1 + 2.0 / 3.0 * (b.1 - a.1));
    cubic_points([p[0], lift(p[0], p[1]), lift(p[2], p[1]), p[2]], out);
}

/// Where a path has got to, and the points that bound it so far.
#[derive(Default)]
struct PathWalk {
    out: Vec<(f64, f64)>,
    cur: (f64, f64),
    start: (f64, f64),
}

impl PathWalk {
    /// One segment: the command `c` (an upper-case one is absolute) with its numbers.
    fn segment(&mut self, c: char, args: &[f64]) {
        let rel = c.is_ascii_lowercase();
        let from = self.cur;
        let at = |k: usize| {
            let (x, y) = (args.get(k).copied().unwrap_or(0.0), args.get(k + 1).copied().unwrap_or(0.0));
            if rel { (from.0 + x, from.1 + y) } else { (x, y) }
        };
        let first = args.first().copied().unwrap_or(0.0);
        match c.to_ascii_uppercase() {
            'M' => {
                self.cur = at(0);
                self.start = self.cur;
                self.out.push(self.cur);
            }
            'L' => {
                self.cur = at(0);
                self.out.push(self.cur);
            }
            'H' => {
                self.cur = (if rel { from.0 + first } else { first }, from.1);
                self.out.push(self.cur);
            }
            'V' => {
                self.cur = (from.0, if rel { from.1 + first } else { first });
                self.out.push(self.cur);
            }
            'Q' => {
                quad_points([from, at(0), at(2)], &mut self.out);
                self.cur = at(2);
            }
            _ => {
                cubic_points([from, at(0), at(2), at(4)], &mut self.out);
                self.cur = at(4);
            }
        }
    }
}

/// How many numbers a path command takes. `None` for one this module does not read (an arc, a smooth curve).
fn path_arity(command: char) -> Option<usize> {
    match command.to_ascii_uppercase() {
        'M' | 'L' => Some(2),
        'H' | 'V' => Some(1),
        'Q' => Some(4),
        'C' => Some(6),
        _ => None,
    }
}

/// The points of an SVG path that bound it: the ends of its segments and the places where a curve turns. `None` for a path with an arc, a smooth curve or a number too many.
fn path_points(d: &str, budget: &mut Budget) -> Option<Vec<(f64, f64)>> {
    budget.take(d.len()).ok()?;
    let tokens = path_tokens(d)?;
    let mut walk = PathWalk::default();
    let mut command: Option<char> = None;
    let mut i = 0usize;
    while i < tokens.len() {
        if let Some(PathToken::Cmd(c)) = tokens.get(i) {
            command = Some(*c);
            i += 1;
            if matches!(*c, 'Z' | 'z') {
                walk.cur = walk.start;
                continue;
            }
        }
        let c = command?;
        let count = path_arity(c)?;
        let args = (0..count)
            .map(|k| match tokens.get(i + k) {
                Some(PathToken::Num(n)) => Some(*n),
                _ => None,
            })
            .collect::<Option<Vec<f64>>>()?;
        i += count;
        walk.segment(c, &args);
        // The numbers that follow a move are lines.
        if c.eq_ignore_ascii_case(&'m') {
            command = Some(if c.is_ascii_lowercase() { 'l' } else { 'L' });
        }
    }
    (!walk.out.is_empty()).then_some(walk.out)
}

/// The box of an extrusion: its profile in x and y, and z from 0 to the style's depth.
fn extrude_box(d: &str, style: &SolidStyle, budget: &mut Budget) -> Option<(V3, V3)> {
    let (lo, hi) = extent2(&path_points(d, budget)?);
    Some(([lo.0, lo.1, 0.0], [hi.0, hi.1, style.depth]))
}

/// The box of a lathe: its profile turned about the y axis from 0 through the style's end angle, from x towards -z, in the style's segments.
fn rotate_box(d: &str, style: &SolidStyle, budget: &mut Budget) -> Option<(V3, V3)> {
    if style.segments == 0 || style.segments > MOST_SEGMENTS {
        return None;
    }
    let profile = path_points(d, budget)?;
    budget.take(profile.len().saturating_mul(style.segments.saturating_add(1))).ok()?;
    let turned = (0..=style.segments).flat_map(|k| {
        let (s, c) = (style.end_angle * k as f64 / style.segments as f64).to_radians().sin_cos();
        profile.iter().map(move |(x, y)| [x * c, *y, -x * s])
    });
    extent3(turned)
}

/// A solid of the scene from its element.
fn solid_of(el: &RawElement, styles: &[KeptStyle], budget: &mut Budget) -> Result<Option<Solid>, Unfit> {
    let kind = local(&el.name);
    if !matches!(kind, "cube" | "sphere" | "extrude" | "rotate") {
        return match kind {
            "scene" => Err(Unfit::Nested),
            "light" => Ok(None),
            _ => Err(Unfit::Unreadable),
        };
    }
    let style = solid_style(styles, attr_local(el, "style-name"));
    let triple_of = |name: &str| attr_local(el, name).and_then(triple);
    let own = match kind {
        "cube" => triple_of("min-edge").zip(triple_of("max-edge")).map(|(a, b)| {
            let pick = |f: fn(f64, f64) -> f64| [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])];
            (pick(f64::min), pick(f64::max))
        }),
        "sphere" => triple_of("center").zip(triple_of("size")).map(|(c, s)| (minus(c, along(s, 0.5)), plus(c, along(s, 0.5)))),
        "extrude" | "rotate" => {
            if (style.back_scale - 100.0).abs() > 1e-9 {
                return Err(Unfit::BackScale);
            }
            let d = attr_local(el, "d").ok_or(Unfit::Unreadable)?;
            if kind == "extrude" { extrude_box(d, &style, budget) } else { rotate_box(d, &style, budget) }
        }
        _ => None,
    };
    let (lo, hi) = own.ok_or(Unfit::Unreadable)?;
    let map = match attr_local(el, "transform") {
        Some(text) => {
            budget.take(text.len())?;
            list_map(&parse_terms(text).ok_or(Unfit::Unreadable)?).ok_or(Unfit::Unreadable)?
        }
        None => IDENTITY,
    };
    Ok(Some(Solid { lo, hi, map }))
}

/// The solids among the children a scene kept, and the work reading them cost. The first thing the fit cannot read is the reason it is not predicted.
fn solids_of(children: &Passthrough, styles: &[KeptStyle]) -> (Result<Vec<Solid>, Unfit>, usize) {
    let mut budget = Budget(MOST_WORK);
    let found = read_solids(children, styles, &mut budget);
    (found, MOST_WORK.saturating_sub(budget.0))
}

fn read_solids(children: &Passthrough, styles: &[KeptStyle], budget: &mut Budget) -> Result<Vec<Solid>, Unfit> {
    let mut out = Vec::new();
    for placed in children.iter() {
        let RawNode::Element(el) = &placed.node else { continue };
        if !el.name.starts_with("dr3d:") {
            continue;
        }
        if out.len() >= MOST_SOLIDS {
            return Err(Unfit::Unreadable);
        }
        if let Some(solid) = solid_of(el, styles, budget)? {
            out.push(solid);
        }
    }
    Ok(out)
}

/// A scene as the fit reads it: its camera and its solids.
#[derive(Clone, Debug)]
pub(crate) struct SceneIn {
    camera: Camera,
    solids: Result<Vec<Solid>, Unfit>,
    /// The work reading the solids cost: the writer charges it to its own budget.
    work: usize,
}

impl SceneIn {
    /// The scene whose attributes `attr` gives and whose children are `children`, the solids' styles looked for in `styles`. `None` for a camera whose attributes are no triples.
    pub(crate) fn of(attr: &dyn Fn(&str) -> Option<String>, children: &Passthrough, styles: &[KeptStyle]) -> Option<SceneIn> {
        let (solids, work) = solids_of(children, styles);
        Some(SceneIn { camera: Camera::of(attr)?, solids, work })
    }
}

// ---- the fit ------------------------------------------------------------------------------------------------------------------------------------------------------

/// The box a scene is written in when its frame is turned by `angle` and the fit is not predicted ((a)'s box): the upright box of the turned frame, about the same middle.
pub(crate) fn upright_box(size: (f64, f64), angle: f64) -> (f64, f64) {
    let (s, c) = angle.sin_cos();
    (size.0 * c.abs() + size.1 * s.abs(), size.0 * s.abs() + size.1 * c.abs())
}

/// The picture of the scene's box under `base`: its eight corners projected.
fn picture(scene: &SceneIn, ax: &Axes, base: &[Term]) -> Result<Vec<(f64, f64)>, Unfit> {
    if scene.camera.perspective && scene.camera.vrp.is_none() {
        return Err(Unfit::NoVrp);
    }
    let solids = scene.solids.as_ref().map_err(|e| *e)?;
    let (lo, hi) = extent3(solids.iter().filter_map(Solid::world_box).flat_map(|(lo, hi)| [lo, hi])).ok_or(Unfit::Unreadable)?;
    let map = list_map(base).ok_or(Unfit::Unreadable)?;
    let points = corners(lo, hi).into_iter().map(|c| ax.project(map.apply(c))).collect::<Option<Vec<(f64, f64)>>>().ok_or(Unfit::Unreadable)?;
    let (qlo, qhi) = extent2(&points);
    if qhi.0 - qlo.0 <= 1e-9 || qhi.1 - qlo.1 <= 1e-9 {
        return Err(Unfit::Unreadable);
    }
    Ok(points)
}

/// What the fit gives: the terms added, and the box (the middle and the size, inches, y up).
struct Fit {
    added: Vec<String>,
    centre: (f64, f64),
    size: (f64, f64),
}

/// The ratio of the frame `size`'s proportions to the picture's (x over y): 1 for a frame in the scene's own proportions.
fn ratio(points: &[(f64, f64)], size: (f64, f64)) -> f64 {
    let (lo, hi) = extent2(points);
    (size.0 / (hi.0 - lo.0)) / (size.1 / (hi.1 - lo.1))
}

/// The terms to add to `base` and the box, for a frame (its middle and its size, inches, y up) turned by `turn` (radians).
fn fit(scene: &SceneIn, ax: &Axes, base: &[Term], frame: ((f64, f64), (f64, f64)), turn: f64) -> Result<Fit, Unfit> {
    let points = picture(scene, ax, base)?;
    let (qlo, qhi) = extent2(&points);
    let (centre, size) = frame;
    let sy = size.1 / (qhi.1 - qlo.1);
    let mut k = ratio(&points, size);
    let stretch = (k - 1.0).abs() > NO_STRETCH;
    if !stretch {
        k = 1.0;
    }
    let (s, c) = turn.sin_cos();
    let carry = |p: (f64, f64)| (p.0 * k * c - p.1 * s, p.0 * k * s + p.1 * c);
    let moved: Vec<(f64, f64)> = points.iter().map(|p| carry(*p)).collect();
    let (lo, hi) = extent2(&moved);
    let middle = carry(((qlo.0 + qhi.0) / 2.0, (qlo.1 + qhi.1) / 2.0));
    let mut added = Vec::with_capacity(2);
    if stretch {
        added.push(ax.stretch_term(k));
    }
    added.push(ax.turn_term(turn));
    Ok(Fit {
        added,
        centre: (centre.0 + sy * ((lo.0 + hi.0) / 2.0 - middle.0), centre.1 + sy * ((lo.1 + hi.1) / 2.0 - middle.1)),
        size: (sy * (hi.0 - lo.0), sy * (hi.1 - lo.1)),
    })
}

// ---- the list of terms ----------------------------------------------------------------------------------------------------------------------------------------

fn still(turn: f64) -> bool {
    super::own::wrap_turn(turn).abs() <= NO_TURN
}

/// The list without the terms DiaCraft added for the turn the scene had (`was`): the turn term, and the stretch before it. A turn term the camera does not say, or one that is not last, leaves
/// the list as it is.
fn strip_added(held: &str, scene: &SceneIn, ax: &Axes, was: &Was) -> String {
    let mut list = held.trim().to_owned();
    if still(was.turn) {
        return list;
    }
    let cut = |list: &mut String, from: usize| {
        list.truncate(from);
        *list = list.trim_end().to_owned();
    };
    let last = |list: &str| spans_of(list).and_then(|spans| spans.last().copied());
    let Some((from, to)) = last(&list) else { return list };
    if !list.get(from..to).is_some_and(|term| same_term(term, &ax.turn_term(was.turn))) {
        return list;
    }
    cut(&mut list, from);
    let Some((from, to)) = last(&list) else { return list };
    let before = list.get(..from).unwrap_or_default();
    let expected = parse_terms(before).and_then(|base| picture(scene, ax, &base).ok()).map(|points| ax.stretch_term(ratio(&points, was.size)));
    if expected.is_some_and(|stretch| list.get(from..to).is_some_and(|term| same_term(term, &stretch))) {
        cut(&mut list, from);
    }
    list
}

/// The list with the mirror of each axis of `toggled` (x, y) put last, or taken out when the list already ends with it, so that a flip and a flip back leave the list as it was.
fn mirrored_list(held: &str, ax: &Axes, toggled: (bool, bool)) -> String {
    let mirrors = [ax.mirror_term(0), ax.mirror_term(1)];
    let spans = spans_of(held).unwrap_or_default();
    let term = |(from, to): (usize, usize)| held.get(from..to).unwrap_or_default();
    // The mirrors the list ends with: they commute, so any of them may be taken out.
    let first = spans.iter().rposition(|s| !mirrors.iter().any(|m| same_term(term(*s), m))).map_or(0, |at| at + 1);
    let mut gone: Vec<usize> = Vec::new();
    let mut put: Vec<&str> = Vec::new();
    for (axis, mirror) in mirrors.iter().enumerate() {
        if !(if axis == 0 { toggled.0 } else { toggled.1 }) {
            continue;
        }
        match (first..spans.len()).rev().find(|i| !gone.contains(i) && spans.get(*i).is_some_and(|s| same_term(term(*s), mirror))) {
            Some(i) => gone.push(i),
            None => put.push(mirror),
        }
    }
    if gone.is_empty() {
        let mut out = held.trim().to_owned();
        for mirror in put {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(mirror);
        }
        return out;
    }
    let kept = spans.iter().enumerate().filter(|(i, _)| !gone.contains(i)).map(|(_, s)| term(*s));
    kept.chain(put).collect::<Vec<&str>>().join(" ")
}

fn joined(list: &str, added: &[String]) -> String {
    let mut out = list.to_owned();
    for term in added {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(term);
    }
    out
}

/// What the scene was written with: the turn it has in DiaCraft's data and the size of its frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Was {
    pub turn: f64,
    pub size: (f64, f64),
}

/// What the scene is now: the middle of its frame and its size (inches, y up), and its turn (radians, its flips undone).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Now {
    pub centre: (f64, f64),
    pub size: (f64, f64),
    pub turn: f64,
}

/// A scene written for the turn and the flips it has now.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Turned {
    /// The scene's `dr3d:transform`: empty for no term left.
    pub list: String,
    /// The middle and the size of the box it is written in (inches, y up).
    pub centre: (f64, f64),
    pub size: (f64, f64),
    /// Why the box is (a)'s and not the fit's: the save notes it.
    pub unfit: Option<Unfit>,
    /// The work reading the solids cost, which the writer charges.
    pub work: usize,
}

/// **A scene's `dr3d:transform` and box for the flips and the turn it has now** (the bullet on objects written again, items 5 and 6): the list `held` without the terms DiaCraft added for the turn
/// it had (`was`), the mirror of each axis of `toggled` put last (or taken out, when the list ends with it), and, for a turn, the terms the fit works out ([`fit`]) with the box it makes.
/// With no turn the box is the frame. `None` for a camera that gives no axis.
pub(crate) fn turned_scene(held: &str, scene: &SceneIn, toggled: (bool, bool), was: &Was, now: &Now) -> Option<Turned> {
    let ax = Axes::of(&scene.camera)?;
    let mirrored = mirrored_list(&strip_added(held, scene, &ax, was), &ax, toggled);
    if still(now.turn) {
        return Some(Turned { list: mirrored, centre: now.centre, size: now.size, unfit: None, work: scene.work });
    }
    let outcome = parse_terms(&mirrored).ok_or(Unfit::Unreadable).and_then(|base| fit(scene, &ax, &base, (now.centre, now.size), now.turn));
    Some(match outcome {
        Ok(fit) => Turned { list: joined(&mirrored, &fit.added), centre: fit.centre, size: fit.size, unfit: None, work: scene.work },
        Err(why) => Turned {
            list: joined(&mirrored, &[ax.turn_term(now.turn)]),
            centre: now.centre,
            size: upright_box(now.size, now.turn),
            unfit: Some(why),
            work: scene.work,
        },
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use diacraft_doc::{Placed, RawAttrs};

    use super::*;

    fn element(name: &str, attrs: &[(&str, &str)]) -> Placed {
        Placed {
            after: 0,
            node: RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: Vec::new() }),
        }
    }

    const TRIANGLE: &str = "M0 0 L0 2000 3000 2000 Z";

    fn scene_in(attrs: &[(&str, &str)], solids: Vec<Placed>, styles: &[KeptStyle]) -> SceneIn {
        let attrs: Vec<(String, String)> = attrs.iter().map(|(n, v)| ((*n).to_owned(), (*v).to_owned())).collect();
        let get = move |name: &str| attrs.iter().find(|(n, _)| n == name).map(|(_, v)| v.clone());
        SceneIn::of(&get, &Passthrough::from_nodes(solids), styles).expect("a camera")
    }

    fn scene_of(attrs: &[(&str, &str)], solids: Vec<Placed>) -> SceneIn {
        scene_in(attrs, solids, &[])
    }

    const LO_CAMERA: [(&str, &str); 3] =
        [("dr3d:projection", "perspective"), ("dr3d:vrp", "(0 0 10288.5714285714)"), ("dr3d:vpn", "(0 0 288.571428571429)")];

    fn assert_near(got: f64, want: f64, tolerance: f64, what: &str) {
        assert!((got - want).abs() <= tolerance, "{what}: {got} is not {want}");
    }

    /// The box of the written scene as (left, top, width, height), inches y down, for a frame given the same way.
    fn corner_box(t: &Turned) -> (f64, f64, f64, f64) {
        (t.centre.0 - t.size.0 / 2.0, 11.0 - t.centre.1 - t.size.1 / 2.0, t.size.0, t.size.1)
    }

    /// A frame (left, top, width, height, inches y down) on a page 11 in high, as the middle and the size (y up).
    fn frame((x, y, w, h): (f64, f64, f64, f64)) -> ((f64, f64), (f64, f64)) {
        ((x + w / 2.0, 11.0 - y - h / 2.0), (w, h))
    }

    fn run(scene: &SceneIn, held: &str, frame_in: (f64, f64, f64, f64), degrees: f64, toggled: (bool, bool)) -> Turned {
        let (centre, size) = frame(frame_in);
        let was = Was { turn: 0.0, size };
        turned_scene(held, scene, toggled, &was, &Now { centre, size, turn: degrees.to_radians() }).expect("an axis")
    }

    fn assert_box(t: &Turned, want: (f64, f64, f64, f64), tolerance: f64) {
        let got = corner_box(t);
        for (g, w, what) in [(got.0, want.0, "x"), (got.1, want.1, "y"), (got.2, want.2, "width"), (got.3, want.3, "height")] {
            assert_near(g, w, tolerance, what);
        }
    }

    #[test]
    fn v140_a_parallel_scene_whose_frame_is_not_in_its_proportions_is_stretched_then_turned() {
        let scene = scene_of(&[("dr3d:projection", "parallel")], vec![element("dr3d:extrude", &[("svg:d", TRIANGLE)])]);
        let t = run(&scene, "", (2.0, 1.5, 2.5, 2.5), 30.0, (false, false));
        assert_eq!(t.list, "scale (0.6666666667 1 1) rotatez (30)");
        assert_box(&t, (1.54247, 1.04247, 3.41506, 3.41506), 1e-5);
        assert_eq!(t.unfit, None);
        // With FlipX as well: the mirror, the stretch, the turn.
        let t = run(&scene, "", (2.0, 1.5, 2.5, 2.5), 30.0, (true, false));
        assert_eq!(t.list, "scale (-1 1 1) scale (0.6666666667 1 1) rotatez (30)");
        // Turned back, the list is the file's own, whatever the frame.
        let (centre, size) = frame((2.0, 1.5, 2.5, 2.5));
        let was = Was { turn: 30.0_f64.to_radians(), size };
        let back = turned_scene(&t.list, &scene, (true, false), &was, &Now { centre, size, turn: 0.0 }).expect("an axis");
        assert_eq!(back.list, "");
        assert_box(&back, (2.0, 1.5, 2.5, 2.5), 1e-9);
    }

    #[test]
    fn v147_a_cube_at_a_slant_needs_no_stretch() {
        let mut attrs = LO_CAMERA.to_vec();
        attrs.push(("dr3d:vup", "(0 1 0)"));
        let cube = element("dr3d:cube", &[("dr3d:min-edge", "(-500 -500 -500)"), ("dr3d:max-edge", "(500 500 500)")]);
        let scene = scene_of(&attrs, vec![cube]);
        let t = run(&scene, "rotatey (35) rotatex (25)", (4.0, 3.92059, 3.0, 3.15882), 30.0, (false, false));
        assert_eq!(t.list, "rotatey (35) rotatex (25) rotatez (30)");
        assert_box(&t, (3.6308, 3.93739, 3.61017, 3.07373), 1e-5);
    }

    #[test]
    fn v148_an_extrusion_beside_a_lathe() {
        let extrude = element("dr3d:extrude", &[("svg:d", TRIANGLE), ("dr3d:transform", "translate (-3500 -1000 0)")]);
        let lathe = element("dr3d:rotate", &[("svg:d", "M500 0 L1500 0 L1500 2000 L500 2000 Z"), ("dr3d:transform", "translate (2000 -1000 0)")]);
        let scene = scene_of(&LO_CAMERA, vec![extrude, lathe]);
        let t = run(&scene, "rotatex (20) rotatey (-30)", (3.5, 4.59374, 4.0, 1.81252), 60.0, (false, false));
        assert_eq!(t.list, "rotatex (20) rotatey (-30) rotatez (60)");
        assert_box(&t, (4.23015, 3.36871, 2.89533, 3.9278), 1e-5);
    }

    #[test]
    fn v149_a_camera_that_is_not_straight_on_turns_by_a_matrix() {
        let attrs = [("dr3d:projection", "perspective"), ("dr3d:vrp", "(500 300 6000)"), ("dr3d:vpn", "(0.4 0.3 1)")];
        let cube = element("dr3d:cube", &[("dr3d:min-edge", "(-3000 -1000 -1000)"), ("dr3d:max-edge", "(-1000 1000 1000)")]);
        let extrude = element("dr3d:extrude", &[("svg:d", TRIANGLE), ("dr3d:transform", "translate (1000 -1000 -2000)")]);
        let scene = scene_of(&attrs, vec![cube, extrude]);
        let t = run(&scene, "", (3.5, 4.59903, 4.0, 1.80195), 45.0, (false, false));
        let terms = parse_terms(&t.list).expect("terms");
        assert_eq!(terms.len(), 1, "{}", t.list);
        let want = [
            0.7445971132,
            0.660573281,
            -0.09601082959,
            -0.604337783,
            0.7281950929,
            0.3232765853,
            0.2834624896,
            -0.1826878403,
            0.9414213562,
            359.4086809,
            -255.9420938,
            -66.98084422,
        ];
        assert_eq!(terms[0].name, "matrix");
        for (got, want) in terms[0].args.iter().zip(want) {
            assert_near(*got, want, if want.abs() > 100.0 { 1e-3 } else { 1e-6 }, &t.list);
        }
        assert_box(&t, (3.54465, 3.77059, 3.78557, 3.10343), 1e-5);
    }

    #[test]
    fn v150_a_turn_past_a_quarter_and_past_a_half() {
        let sphere = element("dr3d:sphere", &[("dr3d:center", "(4000 1000 0)"), ("dr3d:size", "(1600 1600 1600)")]);
        let scene = scene_of(&LO_CAMERA, vec![element("dr3d:extrude", &[("svg:d", TRIANGLE)]), sphere]);
        let frame_in = (3.8, 4.70456, 3.4, 1.59089);
        let t = run(&scene, "rotatex (30)", frame_in, 135.0, (false, false));
        assert_eq!(t.list, "rotatex (30) rotatez (135)");
        assert_box(&t, (4.01929, 3.9906, 3.24525, 3.27394), 5e-4);
        let t = run(&scene, "rotatex (30)", frame_in, 250.0, (false, false));
        assert_eq!(t.list, "rotatex (30) rotatez (-110)");
        assert_box(&t, (4.29451, 3.63046, 2.5344, 3.60178), 5e-4);
    }

    #[test]
    fn v151_a_perspective_scene_with_no_vrp_gets_the_upright_box_and_says_so() {
        let cube = element("dr3d:cube", &[("dr3d:min-edge", "(-500 -500 -500)"), ("dr3d:max-edge", "(500 500 500)")]);
        let scene = scene_of(&[("dr3d:projection", "perspective"), ("dr3d:vpn", "(0 0 288.571428571429)")], vec![cube]);
        let t = run(&scene, "rotatey (35) rotatex (25)", (4.0, 3.92059, 3.0, 3.15882), 30.0, (false, false));
        assert_eq!(t.list, "rotatey (35) rotatex (25) rotatez (30)");
        assert_eq!(t.unfit, Some(Unfit::NoVrp));
        let (w, h) = upright_box((3.0, 3.15882), 30.0_f64.to_radians());
        assert_near(t.size.0, w, 1e-9, "width");
        assert_near(t.size.1, h, 1e-9, "height");
    }

    #[test]
    fn the_cases_that_are_not_predicted_say_why() {
        let nested = element("dr3d:scene", &[]);
        let skewed = element("dr3d:cube", &[("dr3d:min-edge", "(0 0 0)"), ("dr3d:max-edge", "(1 1 1)"), ("dr3d:transform", "skewx (3)")]);
        let scaled = element("dr3d:extrude", &[("svg:d", TRIANGLE), ("draw:style-name", "gr2")]);
        let props = RawElement {
            name: Arc::from("style:graphic-properties"),
            attrs: RawAttrs::from_pairs([("dr3d:back-scale", "50%")]),
            children: Vec::new(),
        };
        let style = KeptStyle {
            family: Arc::from("auto:graphic"),
            name: Arc::from("gr2"),
            element: Arc::new(RawElement { name: Arc::from("style:style"), attrs: RawAttrs::new(), children: vec![RawNode::Element(props)] }),
        };
        for (solid, why) in [(nested, Unfit::Nested), (skewed, Unfit::Unreadable), (scaled, Unfit::BackScale)] {
            let scene = scene_in(&[("dr3d:projection", "parallel")], vec![solid], std::slice::from_ref(&style));
            let t = run(&scene, "", (1.0, 1.0, 2.0, 2.0), 30.0, (false, false));
            assert_eq!(t.unfit, Some(why));
        }
    }

    #[test]
    fn a_parallel_scene_is_mirrored_by_a_scale_whatever_its_camera_says_and_a_perspective_one_through_its_eye() {
        let parallel = scene_of(&[("dr3d:projection", "parallel"), ("dr3d:vup", "(1 0 0)")], vec![]);
        let t = run(&parallel, "", (1.0, 1.0, 2.0, 2.0), 0.0, (true, true));
        assert_eq!(t.list, "scale (-1 1 1) scale (1 -1 1)");
        let sideways = scene_of(&[("dr3d:projection", "perspective"), ("dr3d:vup", "(1 0 0)")], vec![]);
        let t = run(&sideways, "", (1.0, 1.0, 2.0, 2.0), 0.0, (true, false));
        assert_eq!(t.list, "matrix (1 0 0 0 -1 0 0 0 1 0 0 0)");
        // Off the z axis the plane holds the eye: the reflection moves the origin.
        let off = scene_of(&[("dr3d:projection", "perspective"), ("dr3d:vrp", "(3000 0 6000)")], vec![]);
        let t = run(&off, "", (1.0, 1.0, 2.0, 2.0), 0.0, (true, false));
        assert_eq!(t.list, "matrix (-1 0 0 0 1 0 0 0 1 6cm 0 0)");
        // A flip back takes the term out again.
        let (centre, size) = frame((1.0, 1.0, 2.0, 2.0));
        let was = Was { turn: 0.0, size };
        let back = turned_scene(&t.list, &off, (true, false), &was, &Now { centre, size, turn: 0.0 }).expect("an axis");
        assert_eq!(back.list, "");
    }

    #[test]
    fn a_path_of_curves_is_boxed_by_its_true_extent() {
        let points = path_points("M0 0 C0 1000 1000 1000 1000 0 Z", &mut Budget(MOST_WORK)).expect("a path");
        let (lo, hi) = extent2(&points);
        assert_eq!((lo, hi.0), ((0.0, 0.0), 1000.0));
        assert_near(hi.1, 750.0, 1e-9, "the curve's top, not its control points'");
        assert!(path_points("M0 0 A5 5 0 0 1 10 10", &mut Budget(MOST_WORK)).is_none());
    }

    #[test]
    fn a_scene_that_costs_more_than_the_budget_is_not_predicted_and_says_so() {
        // A lathe of 4,000 points in 720 segments is 2.9 million points carried, past the work one scene may cost.
        let path: String = std::iter::once("M0 0".to_owned()).chain((1..4000).map(|i| format!(" L{i} {}", i % 7))).collect();
        let props = RawElement {
            name: Arc::from("style:graphic-properties"),
            attrs: RawAttrs::from_pairs([("dr3d:horizontal-segments", "720")]),
            children: Vec::new(),
        };
        let style = KeptStyle {
            family: Arc::from("auto:graphic"),
            name: Arc::from("gr2"),
            element: Arc::new(RawElement { name: Arc::from("style:style"), attrs: RawAttrs::new(), children: vec![RawNode::Element(props)] }),
        };
        let lathe = element("dr3d:rotate", &[("svg:d", path.as_str()), ("draw:style-name", "gr2")]);
        let scene = scene_in(&[("dr3d:projection", "parallel")], vec![lathe], std::slice::from_ref(&style));
        let t = run(&scene, "", (1.0, 1.0, 2.0, 2.0), 30.0, (false, false));
        assert_eq!(t.unfit, Some(Unfit::Unreadable));
        assert!(t.work <= MOST_WORK);
    }
}
