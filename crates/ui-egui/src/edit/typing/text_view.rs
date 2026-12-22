
/// The longest side of a picture the editor draws, in device pixels, whatever the graphics back end takes.
const MOST_SIDE_PX: f32 = 4096.0;

/// What a drawing and a layout are made from: which drawing and which of its revisions, what is edited, and the characters in the editor.
#[derive(Clone, PartialEq)]
struct Key {
    generation: u64,
    revision: u64,
    target: Target,
    text: String,
}

/// A picture the editor drew, kept while what it was drawn from stays the same.
struct Drawn {
    of: Of,
    texture: TextureHandle,
    /// Where it lies, in points.
    rect: Rect,
}

    pub painter: &'a Painter,
    pub t: &'a Tokens,
    pub cx: &'a Cx,
    pub frame: PageFrame,
    pub grid: &'a dyn Fn(&Painter),
}

/// The page under the editor: the drawing it is drawn from and what that comes from, what it covers on the page (paper inches) and the shape whose
/// text it leaves out.
struct Under<'a> {
    doc: &'a Arc<Document>,
    key: Key,
    covered: PaperRect,
    omit: Option<&'a ShapeText>,
}

/// What a picture was drawn from: the drawing and text, its device pixels, destination on screen and raster transform, and whether the editor supplies the label.
type Of = (Key, [u32; 4], Rect, Affine, bool);

/// The block and every line, including overflow, in the block's frame (paper inches, y up).
fn extent(text: &ShapeText) -> PaperRect {
    let (w, h) = text.size;
    let mut out = PaperRect::new(0.0, 0.0, w, h);
    for line in &text.laid.lines {
        let bullet = line.bullet.as_ref().and_then(|b| b.glyphs.first()).map_or(line.x, |g| g.x.min(line.x));
        let slack = line.height / 2.0;
        let row = PaperRect::new(bullet - slack, line.bottom - slack, line.x + line.width + slack, line.top + slack);
        if row.is_finite() {
            out = out.union(row);
        }
    }
    out
}

/// A transform that is only a move (paper inches to paper inches): the block stands upright on the page.
fn is_upright(a: Affine) -> bool {
    let [a, b, c, d, ..] = a.as_coeffs();
    (a - 1.0).abs() < 1.0e-6 && b.abs() < 1.0e-6 && c.abs() < 1.0e-6 && (d - 1.0).abs() < 1.0e-6
}

/// The upright form of a block's transform: itself when it only moves the block, else the block about the same middle, upright.
fn upright(to_paper: Affine, (w, h): (f64, f64)) -> Affine {
    if is_upright(to_paper) {
        return to_paper;
    }
    let middle = to_paper * Point::new(w / 2.0, h / 2.0);
    Affine::translate((middle.x - w / 2.0, middle.y - h / 2.0))
}

/// The pixels of a screen rectangle: `rect` grown to whole device pixels and cut to `within` and to the largest picture. `None` for nothing to draw.
fn pixels(rect: Rect, within: Rect, ppp: f32) -> Option<(Rect, [u32; 4])> {
    let cut = rect.intersect(within);
    if !(ppp.is_finite() && ppp > 0.0 && cut.is_finite() && cut.width() > 0.0 && cut.height() > 0.0) {
        return None;
    }
    let (x, left, width) = pixel_axis(cut.left(), cut.right(), ppp)?;
    let (y, top, height) = pixel_axis(cut.top(), cut.bottom(), ppp)?;
    Some((Rect::from_x_y_ranges(x, y), [left, top, width, height]))
}

/// The crop used for all editor layers, limited to the backend's texture size before rasterization.
fn texture_pixels(ctx: &Context, rect: Rect, within: Rect) -> Option<(Rect, [u32; 4])> {
    let ppp = ctx.pixels_per_point();
    let (screen, [x, y, width, height]) = pixels(rect, within, ppp)?;
    let limit = ctx.input(|i| i.max_texture_side.min(MOST_SIDE_PX as usize)) as u32;
    if limit == 0 {
        return None;
    }
    let (width, height) = (width.min(limit), height.min(limit));
    let size = vec2(width as f32 / ppp, height as f32 / ppp);
    Some((Rect::from_min_size(screen.min, size), [x, y, width, height]))
}

/// The rounded screen interval and its texture key (device origin and pixel count) for one clipped axis.
fn pixel_axis(min: f32, max: f32, ppp: f32) -> Option<(RangeInclusive<f32>, u32, u32)> {
    let origin = (min * ppp).floor();
    let size = ((max * ppp).ceil() - origin).clamp(1.0, MOST_SIDE_PX);
    let start = origin / ppp;
    let end = start + size / ppp;
    if !(start.is_finite() && end.is_finite() && (1.0..=MOST_SIDE_PX).contains(&size)) {
        return None;
    }
    // A negative device origin is kept as its bits in the key.
    Some((start..=end, origin as i32 as u32, size as u32))
}

/// Keeps `slot` as the texture `name` holding `rendered`.
fn upload(ctx: &Context, slot: &mut Option<Drawn>, name: &str, of: Of, rect: Rect, rendered: diacraft_render::Rendered) {
    let size = [rendered.width as usize, rendered.height as usize];
    if rendered.rgba_premul.len() != size[0].saturating_mul(size[1]).saturating_mul(4) || rendered.rgba_premul.is_empty() {
        *slot = None;
        return;
    }
    let image = ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul);
    let texture = match slot.take() {
        Some(mut old) => {
            old.texture.set(image, TextureOptions::LINEAR);
            old.texture
        }
        None => ctx.load_texture(name, image, TextureOptions::LINEAR),
    };
    *slot = Some(Drawn { of, texture, rect });
}

    if shown { Stroke::new(2.0, t.text_caret) } else { Stroke::NONE }
}

