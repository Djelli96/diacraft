//! What the walk of a drawing finds, in the pixels of the root viewport (y down), before it becomes shapes.

use std::rc::Rc;

use diacraft_color::Rgba;
use kurbo::{BezPath, Point, Rect, Vec2};

use super::style::Anchor;

/// A colour with the share of it that is see-through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Colour {
    pub rgb: Rgba,
    pub trans: f64,
}

/// What a fill or a line is painted with.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Ink {
    Solid(Colour),
    /// A linear gradient: the share along it of a point `p` of the viewport is `normal · p + offset`.
    Linear {
        normal: Vec2,
        offset: f64,
        stops: Rc<[(f64, Colour)]>,
    },
    /// A round gradient from the middle of the box.
    Radial {
        stops: Rc<[(f64, Colour)]>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Line {
    pub ink: Ink,
    /// The width in pixels.
    pub width: f64,
    /// The widest the line paints under the element's map, in pixels: its width times the larger singular value of the map's linear part.
    pub widest: f64,
    /// The shape cell `LineCap`: 0 round, 1 flat, 2 projecting.
    pub cap: u8,
    /// The shape cell `LinePattern`: 1 solid, 2 dashed, 3 dotted, 4 a dash and a dot.
    pub pattern: u8,
    /// The box of the tips of the SVG's mitred corners, which reach past half the width, in viewport pixels. The shapes made do not use it;
    /// a clip path has to hold it.
    pub corners: Option<Rect>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Paint {
    pub fill: Option<Ink>,
    pub line: Option<Line>,
}

/// The title and the description of an element (alt text).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Alt {
    pub title: Option<String>,
    pub description: Option<String>,
}

/// How an element's own axes lie in the viewport: where its x axis points, and whether they are mirrored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Axes {
    pub x: Vec2,
    pub mirrored: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct ShapeItem {
    pub path: BezPath,
    /// A circle or an ellipse: its centre and the images of its two radii.
    pub ellipse: Option<(Point, Vec2, Vec2)>,
    pub axes: Axes,
    pub paint: Paint,
    pub alt: Alt,
}

/// A run of letters of one look.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Run {
    pub text: String,
    pub family: Option<Rc<str>>,
    /// The size in pixels.
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub colour: Colour,
}

/// A line of a text block: its runs, and how far below the block's first baseline its baseline is, in pixels.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct TextLine {
    pub runs: Vec<Run>,
    pub below: f64,
}

/// The positions an element gave its letters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Letters {
    /// Where the last one starts, as a distance along the axis from the viewport's origin.
    pub end: f64,
    /// Whether there was more than one.
    pub several: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct TextItem {
    pub lines: Vec<TextLine>,
    pub anchor: Anchor,
    /// Where the first baseline begins (or its middle or end, by the anchor), in viewport pixels.
    pub origin: Point,
    pub axes: Axes,
    pub right_to_left: bool,
    /// Where the letters were placed, when the element gave positions for them.
    pub letters: Option<Letters>,
    pub alt: Alt,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct GroupItem {
    pub items: Vec<Item>,
    pub alt: Alt,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Item {
    Shape(Box<ShapeItem>),
    Text(Box<TextItem>),
    Group(Box<GroupItem>),
}

impl Item {
    /// The alt text the item carries.
    pub(super) fn alt_mut(&mut self) -> &mut Alt {
        match self {
            Item::Shape(s) => &mut s.alt,
            Item::Text(t) => &mut t.alt,
            Item::Group(g) => &mut g.alt,
        }
    }
}
