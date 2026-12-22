
use std::f64::consts::PI;

use super::units;
use crate::error::OdgError;
#[allow(clippy::enum_variant_names)]
/// A reader of SVG path data's tokens. **The writer reads a path with this one too** (`write/route.rs`, `shifted`): what the reader reads as a path the writer
/// reads as one, and a path the reader refuses the writer leaves as it is.
    fn done(&mut self) -> bool {
        self.skip();
        self.at >= self.bytes.len()
    }
}

    let mut out: Vec<Section> = Vec::new();
    let mut sub: Option<Building> = None;
    let mut pen = (0.0, 0.0);
    // The second control point of the last cubic, or the control of the last quadratic, for `S` and `T`.
    let mut last_cubic: Option<(f64, f64)> = None;
    let mut last_quad: Option<(f64, f64)> = None;
    let mut command: Option<u8> = None;
    let finish = |sub: Option<Building>, out: &mut Vec<Section>| {
    };
        let rel = |p: (f64, f64), pen: (f64, f64)| if relative { (p.0 + pen.0, p.1 + pen.1) } else { p };
        let pair = |t: &mut Tokens<'_>| -> Result<(f64, f64), Malformed> { Ok((t.number()?, t.number()?)) };
        let res: Result<(), Malformed> = (|| {
            match c.to_ascii_uppercase() {
                b'M' => {
                    let p = rel(pair(&mut t)?, pen);
                    finish(sub.take(), &mut out);
                    let s = vb.share(p.0, p.1);
                    sub = Some(Building { rows: vec![Row::RelMoveTo(s.0, s.1)], start: p, closed: false });
                    pen = p;
                    last_cubic = None;
                    last_quad = None;
                }
                b'Z' => {
                    if let Some(b) = sub.as_mut() {
                        if pen != b.start {
                            let s = vb.share(b.start.0, b.start.1);
                            b.rows.push(Row::RelLineTo(s.0, s.1));
                        }
                        b.closed = true;
                        pen = b.start;
                        let start = b.start;
                        finish(sub.take(), &mut out);
                        // A command after `Z` that is not a move starts a new subpath at the same point (SVG's rule).
                        let s = vb.share(start.0, start.1);
                        sub = Some(Building { rows: vec![Row::RelMoveTo(s.0, s.1)], start, closed: false });
                    }
                    last_cubic = None;
                    last_quad = None;
                }
                other => {
                    let b = sub.get_or_insert_with(|| {
                    });
                    match other {
                        b'L' => {
                            let p = rel(pair(&mut t)?, pen);
                            let s = vb.share(p.0, p.1);
                            b.rows.push(Row::RelLineTo(s.0, s.1));
                            pen = p;
                            last_cubic = None;
                            last_quad = None;
                        }
                        b'H' => {
                            let x = t.number()?;
                            let p = (if relative { x + pen.0 } else { x }, pen.1);
                            let s = vb.share(p.0, p.1);
                            b.rows.push(Row::RelLineTo(s.0, s.1));
                            pen = p;
                            last_cubic = None;
                            last_quad = None;
                        }
                        b'V' => {
                            let y = t.number()?;
                            let p = (pen.0, if relative { y + pen.1 } else { y });
                            let s = vb.share(p.0, p.1);
                            b.rows.push(Row::RelLineTo(s.0, s.1));
                            pen = p;
                            last_cubic = None;
                            last_quad = None;
                        }
                        b'C' | b'S' => {
                            let c1 = if other == b'C' {
                                rel(pair(&mut t)?, pen)
                            } else {
                                last_cubic.map_or(pen, |(x, y)| (2.0 * pen.0 - x, 2.0 * pen.1 - y))
                            };
                            let c2 = rel(pair(&mut t)?, pen);
                            let p = rel(pair(&mut t)?, pen);
                            let (s1, s2, s) = (vb.share(c1.0, c1.1), vb.share(c2.0, c2.1), vb.share(p.0, p.1));
                            b.rows.push(Row::RelCubBezTo { x: s.0, y: s.1, a: s1.0, b: s1.1, c: s2.0, d: s2.1 });
                            pen = p;
                            last_cubic = Some(c2);
                            last_quad = None;
                        }
                        b'Q' | b'T' => {
                            let q = if other == b'Q' {
                                rel(pair(&mut t)?, pen)
                            } else {
                                last_quad.map_or(pen, |(x, y)| (2.0 * pen.0 - x, 2.0 * pen.1 - y))
                            };
                            let p = rel(pair(&mut t)?, pen);
                            let (sq, s) = (vb.share(q.0, q.1), vb.share(p.0, p.1));
                            b.rows.push(Row::RelQuadBezTo { x: s.0, y: s.1, a: sq.0, b: sq.1 });
                            pen = p;
                            last_quad = Some(q);
                            last_cubic = None;
                        }
                        b'A' => {
                            let p = rel(pair(&mut t)?, pen);
                            arc_rows(&mut b.rows, pen, (rx, ry, phi), (large, sweep), p, vb, size);
                            pen = p;
                            last_cubic = None;
                            last_quad = None;
                        }
                        _ => return Err(Malformed),
                    }
                }
            }
            Ok(())
        })();
    finish(sub, &mut out);
    Ok(Ok(out))
mod tests {
    use super::*;

    fn vb(w: f64, h: f64) -> ViewBox {
        ViewBox { left: 0.0, top: 0.0, width: w, height: h }
    }
    #[test]
}
