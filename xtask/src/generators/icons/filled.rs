
/// The most bytes of one icon file of a filled set.
pub const MAX_FILLED_BYTES: usize = 64 * 1024;
/// The most XML nodes of one file: the editor's markup is counted too.
const MAX_XML_NODES: u32 = 2_048;
/// The most numbers of one dash list.
const MAX_DASH_NUMBERS: usize = 16;
/// The most colours a list names.
pub const MAX_COLOURS: usize = 8;
/// The longer side of the view box while the areas are worked out, in units of the path operations.
const WORK_SIDE: f64 = 1_000.0;
const SVG_NAMESPACE: &str = "http://www.w3.org/2000/svg";
const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
/// The editor namespaces whose attributes and `namedview` say nothing about the picture.
const EDITOR_NAMESPACES: [&str; 2] = ["http://www.inkscape.org/namespaces/inkscape", "http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd"];

/// Where a label's line stands on its point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    Start,
    Middle,
    End,
}

/// A label: its words and where they stand, as shares of the view box (y up, at the line's base), its size as a share of the view box's height.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub text: String,
    pub at: Pt,
    pub size: f64,
    pub anchor: Anchor,
    pub colour: Rgb,
    pub bold: bool,
}

/// The area one paint shows: closed outlines, each a run that ends where it starts.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub colour: Rgb,
    pub runs: Vec<Run>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Filled {
    /// The view box's width and height, in its units.
    pub width: f64,
    pub height: f64,
    /// One area for each paint of the list, in its order (bottom first); an area may be empty.
    pub layers: Vec<Layer>,
    pub labels: Vec<Label>,
}

/// What a part is painted with.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Paint {
    None,
    Colour(Rgb),
}


/// A colour written `#rgb` or `#rrggbb`.
pub fn colour(text: &str) -> Option<Rgb> {
    let hex = text.trim().strip_prefix('#')?;
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let digit = |i: usize, long: bool| -> Option<u8> {
        if long {
            u8::from_str_radix(hex.get(i * 2..i * 2 + 2)?, 16).ok()
        } else {
            let one = u8::from_str_radix(hex.get(i..=i)?, 16).ok()?;
            Some(one * 17)
        }
    };
    match hex.len() {
        3 => Some([digit(0, false)?, digit(1, false)?, digit(2, false)?]),
        6 => Some([digit(0, true)?, digit(1, true)?, digit(2, true)?]),
        _ => None,
    }
}

/// A name of the file as an error shows it: short, and with no control characters.
fn clip(name: &str) -> String {
    name.chars().filter(|c| !c.is_control()).take(40).collect()
}

/// A length: a number, with `px` or no unit.
fn length(text: &str) -> Option<f64> {
    let text = text.trim();
    svg::plain_number(text.strip_suffix("px").unwrap_or(text))
}

/// A dash list: `none`, or at most [`MAX_DASH_NUMBERS`] lengths of 0 or more that add up to more than 0 (a list of zeros draws the line whole).
fn dashes(text: &str) -> Result<Vec<f64>, String> {
    let text = text.trim();
    if text == "none" {
        return Ok(Vec::new());
    }
    let bad = || format!("`stroke-dasharray: {}` is not a list of lengths the importer reads", clip(text));
    let mut out = Vec::new();
    for part in text.split([',', ' ', '\t', '\n', '\r']).filter(|p| !p.is_empty()) {
        if out.len() >= MAX_DASH_NUMBERS {
            return Err(bad());
        }
        out.push(length(part).filter(|n| *n >= 0.0).ok_or_else(bad)?);
    }
    if out.is_empty() {
        return Err(bad());
    }
    if out.iter().sum::<f64>() <= 0.0 {
        return Ok(Vec::new());
    }
    if out.len() % 2 == 1 {
        out.extend_from_within(..);
    }
    Ok(out)
}

/// The root's view box: `(x, y, width, height)`.
fn view_box(root: roxmltree::Node<'_, '_>) -> Result<(f64, f64, f64, f64), String> {
    let text = root.attribute("viewBox").ok_or("`svg` has no `viewBox`")?;
    let mut numbers = Vec::new();
    for part in text.split([' ', '\t', '\r', '\n', ',']).filter(|p| !p.is_empty()) {
        if numbers.len() >= 4 {
            return Err("`viewBox` has more than four numbers".to_owned());
        }
        numbers.push(svg::plain_number(part).ok_or("`viewBox` has a number the importer does not read")?);
    }
    match numbers.as_slice() {
        [x, y, w, h] if *w > 0.0 && *h > 0.0 => Ok((*x, *y, *w, *h)),
        _ => Err("`viewBox` needs four numbers with a width and a height above 0".to_owned()),
    }
}

/// The root element's own attributes: its view box, a size in a unit, and what the editor keeps; any other is refused.
fn root_attributes(root: roxmltree::Node<'_, '_>) -> Result<(), String> {
    for attribute in root.attributes() {
        match attribute.namespace() {
            Some(ns) if EDITOR_NAMESPACES.contains(&ns) || ns == XML_NAMESPACE => continue,
            Some(_) => return Err(format!("unsupported attribute `{}` on `svg`", clip(attribute.name()))),
            None => {}
        }
        match attribute.name() {
            "viewBox" | "id" | "version" => {}
            "width" | "height" => {
                let value = attribute.value().trim();
                let number = ["mm", "cm", "in", "pt", "pc", "px"].iter().find_map(|unit| value.strip_suffix(unit)).unwrap_or(value);
                if !svg::plain_number(number).is_some_and(|n| n > 0.0) {
                    return Err(format!("`{}` must be a length above 0", attribute.name()));
                }
            }
            other => return Err(format!("unsupported attribute `{}` on `svg`", clip(other))),
        }
    }
    Ok(())
}

/// Reads one icon file of a filled set, painted with `paints`. The error says in words what is wrong, with no path.
pub fn parse(bytes: &[u8], paints: &Paints) -> Result<Filled, String> {
    if bytes.len() > MAX_FILLED_BYTES {
        return Err(format!("the file is too large ({} bytes, at most {MAX_FILLED_BYTES})", bytes.len()));
    }
    if paints.colours.is_empty() || paints.colours.len() > MAX_COLOURS {
        return Err(format!("a list names from 1 to {MAX_COLOURS} paints"));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "the file is not UTF-8 XML".to_owned())?;
    let options = roxmltree::ParsingOptions { allow_dtd: false, nodes_limit: MAX_XML_NODES, ..roxmltree::ParsingOptions::default() };
    let xml = roxmltree::Document::parse_with_options(text, options).map_err(|e| format!("not XML the importer reads: {e}"))?;
    if xml.descendants().any(|n| n.is_pi()) {
        return Err("a processing instruction is not read".to_owned());
    }
    let root = xml.root_element();
    if root.tag_name().name() != "svg" || root.tag_name().namespace() != Some(SVG_NAMESPACE) {
        return Err("the root element is not an SVG `svg` element".to_owned());
    }
    root_attributes(root)?;
    let (x, y, width, height) = view_box(root)?;
    let scale = WORK_SIDE / width.max(height);
    let view = Affine::scale(scale) * Affine::translate((-x, -y));
    let mut reader = Reader { paints, work: (width * scale, height * scale), parts: Vec::new(), labels: Vec::new(), elements: 0 };
    reader.children(root, &Style::default(), view, 0)?;
    if reader.parts.is_empty() {
        return Err("there is no geometry to import".to_owned());
    }
    let layer_of: Vec<usize> = reader.parts.iter().map(|p| p.layer).collect();
    let mut layers = Vec::with_capacity(paints.colours.len());
    for (k, colour) in paints.colours.iter().enumerate() {
        // The bottom paint is all it covers; a paint above is where it is the last thing painted.
        let shows = |inside: &[usize]| {
            if k == 0 { inside.iter().any(|i| layer_of.get(*i) == Some(&0)) } else { inside.last().and_then(|i| layer_of.get(*i)) == Some(&k) }
        };
        layers.push(Layer { colour: *colour, runs: reader.contours(&area, *colour)? });
    }
    Ok(Filled { width, height, layers, labels: reader.labels })
}

/// A colour as six hexadecimal digits.
pub fn hex(c: Rgb) -> String {
    format!("{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

