//! A segment is a `draw:line` of its two ends when its `Geometry` is the line between them ([`super::shapes`]'s `is_line_outline`). A segment whose geometry is its own (the Comm-link's
//! zigzag, the Self Message's loop: masters of the `Fixed1D` kind, whose geometry is not a route and which a reroute leaves alone) was written as that line too, with the geometry carried in
//! DiaCraft's data alone, so that another program drew a straight line where DiaCraft draws a zigzag. **It is written as the outline it draws**: a `draw:polyline` of the points of the
//! geometry on the page, or a `draw:path` when a row is a curve, with the style of the segment (its stroke, its dash, its line ends) as a line has them.
//!
//! * **The place.** The rows of the section are in the segment's own frame (its x along the line from its pin, its y across it): [`segs_of`] takes them to the page by the map of the shape's
//!   frame cells (`own::local_to_parent`, the same map the renderer draws them by) and of the groups around it, so a pin that is not the middle of the ends, a turn and a flip are the
//!   shape's own. The page is measured from its top left in hundredths of a millimetre, as LibreOffice writes a polyline, and [`placed`] gives the box of the outline in those units, the
//!   `svg:viewBox` of that box (`0 0 w h`), and the data (`draw:points` or `svg:d`) in it, each point a whole number as the format asks.
//! * **Only a segment glued at no end**. A polyline has no glue another program keeps: LibreOffice left the end of a Comm-link where it was when a rectangle it was glued to in
//!   DiaCraft moved. A segment of this kind that is glued at an end is a `draw:connector` of the type `line` glued to its shapes, with these points as its path and the geometry in DiaCraft's data
//!   (`Editor::connector_text`); LibreOffice routes it its own way and keeps it glued.
//! * **Arcs and areas** (the General lines Center Drag Circle, 1-D double and Partial layer 1 to 4 were written as a straight `draw:line`). An `ArcTo`, an
//!   `EllipticalArcTo` and a lone `Ellipse` are the arcs DiaCraft draws for them ([`diacraft_geom::circular_arc`] and [`diacraft_geom::elliptical_arc`], the renderer's own arithmetic, with
//!   its fall-backs to the chord), written as cubic curves (`C` in `svg:d`) of at most an eighth of a turn each, **cut where the arc turns on the page** (its leftmost,
//!   rightmost, lowest and highest points), so that the box of the control points is the box of the curve, which is the box another program puts at the frame (LibreOffice moves an
//!   outline whose box does not start at the view box's corner). A section that fills (`NoFill` 0) and is closed (its end within `CLOSED_TOLERANCE` of its start) is a `draw:path`
//!   closed with `Z`, which another program fills with the style's fill, as DiaCraft fills the section; one that fills and is open (filled as if closed and stroked open) has no form
//!   in the markup.
//! * **A composite of cubics** (a Freeform stroke is one `NURBSTo` row of degree 3 with every weight 1) is the Bezier pieces the renderer cuts it into, each cut
//!   again where it turns on the page, as the arcs are, and any piece whose control point still passes the box of its ends halved until it does not, so that the box of the control points is
//!   the box of the curve. Any other spline (a rational one, another degree) has no form here.
//! * **What is not written so** is written as before, a `draw:line` and the geometry in DiaCraft's data: a geometry of more than one section, of a row that is no line, cubic curve or arc,
//!   of a section that fills and is open, has no line or no show, of one row or fewer, and one whose box has no width or no height (every point on a line level with an axis: a view box of
//!   no size is no view box).
//! * **What the reader gives back** is the polyline as a 2-D shape of its box; DiaCraft's data carries the segment's frame over it (the ends, the pose they work out, the geometry), as
//!   `native::Frame::Segment` says, so that a read gives the same shape back and a polyline another program changed is told by its box (`ext::tier3`).
use super::own;
    // The frame's size, which the fall-backs of an arc read (an `ArcTo` whose chord is rounding noise, an `EllipticalArcTo` of ratio 0 on a frame of no height).
    let size = Size::new(own::cell_number(sheet, "Width")?, own::cell_number(sheet, "Height")?);
    // The first point and the pen, in the shape's own frame: an arc is worked out there, as the renderer works it out.
                None => spline_pieces(row, (pen, end), size, &map, &mut out, steps)?,
                    arc_pieces(&circle.on(&map), (arc.start_angle, arc.sweep), (map.apply(pen.x, pen.y), map.apply(end.x, end.y)), &mut out)?;
                        arc_pieces(&ellipse.on(&map), (arc.start_angle, arc.sweep), (map.apply(pen.x, pen.y), map.apply(end.x, end.y)), &mut out)?;
                arc_pieces(&ellipse.on(&map), (0.0, TAU), (start, start), &mut out)?;
    // (A full ellipse has no ends: it is closed whether it fills or not, CodeRabbit s3-05 #16.)
struct Conjugate {
    centre: Point,
    u: (f64, f64),
    v: (f64, f64),
}

/// [`Conjugate`] on the page: the centre and the two half-diameters taken through the shape's map, so that the parameter of a point is the same.
#[derive(Clone, Copy, Debug)]
struct PageEllipse {
    centre: (f64, f64),
    u: (f64, f64),
    v: (f64, f64),
    fn on(&self, map: &Affine) -> PageEllipse {
impl PageEllipse {
    fn point(&self, t: f64) -> (f64, f64) {
    fn tangent(&self, t: f64) -> (f64, f64) {
#[cfg(kani)]
mod kani_proofs {
    //! A piece of a cubic held in the box of its ends (`held_in_its_box`), at its last halving for every cubic, and at the one
    //! before it for every cubic level with the x axis.
    use super::*;
}

#[cfg(test)]
mod tests {
    use super::*;

        for (name, v) in
            [("BeginX", 3.25), ("BeginY", 3.0), ("EndX", 4.75), ("EndY", 3.0), ("PinX", 4.0), ("PinY", 3.0), ("Width", 1.5), ("Height", 0.0)]
    const OPEN: [(&str, f64); 1] = [("NoFill", 1.0)];

        let original: Vec<(f64, f64)> =
            cubics.iter().flat_map(|c| (0..=2000).map(|k| cubic_at(c[0], c[1], c[2], c[3], f64::from(k) / 2000.0))).collect();
        let rows = vec![
            row("MoveTo", 1, 0.0, 0.0),
            row_with("EllipticalArcTo", 2, &[("X", 1.5), ("Y", 0.0), ("A", 0.75), ("B", 0.75), ("C", 0.0), ("D", 1.0)]),
        ];
        assert!(
            matches!(outline.segs.get(2), Some(Seg::Curve(_, _, p)) if (p.0 - 4.0).abs() < 1e-12 && (p.1 - 3.75).abs() < 1e-12),
            "cut at the top"
        );
        let (Some(Seg::Move(first)), Some(Seg::Curve(_, _, last))) = (outline.segs.first(), outline.segs.last()) else {
            panic!("{:?}", outline.segs)
        };
    /// **A lone `Ellipse` that does not fill is a closed path too** (CodeRabbit s3-05 #16): a full turn has no ends, so the path closes with `Z` and no caps show at the seam.
        let ratio_0 = vec![
            row("MoveTo", 1, 0.0, 0.0),
            row_with("EllipticalArcTo", 2, &[("X", 1.5), ("Y", 0.0), ("A", 0.75), ("B", 0.3), ("C", 0.0), ("D", 0.0)]),
        ];
}
