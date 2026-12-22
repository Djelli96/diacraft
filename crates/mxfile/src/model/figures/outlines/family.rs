
/// What a shape's name says it is (the table): the outline it gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    /// No name, `label`, `rectangle`, `rect`, `text` and `table`: the box.
    Box,
    Ellipse,
    DoubleEllipse,
    Rhombus,
    Triangle,
    Hexagon,
    Parallelogram,
    Trapezoid,
    Step,
    Process,
    Note,
    Card,
    /// `cylinder3`, `cylinder2`, `cylinder` and `datastore`.
    Cylinder,
    Document,
    Line,
    PartialRect,
    Waypoint,
    Swimlane,
    Stencil,
    /// Any other name, `mxgraph.*` included: the box as a stand-in (S-R13), counted by its name.
    Stand,
}

impl Family {
    /// The family of a `shape` value (`None` when the style names none, or `none` took it away).
        match name {
            None | Some("label" | "rectangle" | "rect" | "text" | "table") => Family::Box,
            Some("ellipse") => Family::Ellipse,
            Some("doubleEllipse") => Family::DoubleEllipse,
            Some("rhombus") => Family::Rhombus,
            Some("triangle") => Family::Triangle,
            Some("hexagon") => Family::Hexagon,
            Some("parallelogram") => Family::Parallelogram,
            Some("trapezoid") => Family::Trapezoid,
            Some("step") => Family::Step,
            Some("process") => Family::Process,
            Some("note") => Family::Note,
            Some("card") => Family::Card,
            Some("cylinder3" | "cylinder2" | "cylinder" | "datastore") => Family::Cylinder,
            Some("document") => Family::Document,
            Some("line") => Family::Line,
            Some("partialRectangle") => Family::PartialRect,
            Some("waypoint") => Family::Waypoint,
            Some("swimlane") => Family::Swimlane,
            Some("image") => Family::Image,
            Some(other) if crate::style::keys::stencil_payload(other).is_some() => Family::Stencil,
            Some(_) => Family::Stand,
        }
    }

    /// What kind of corners `rounded=1` rounds (S-R19): `None` for the shapes that have none.
        match self {
            Family::Box | Family::Process | Family::Swimlane | Family::PartialRect | Family::Stand | Family::Image => Some(Corners::Box),
            Family::Rhombus
            | Family::Triangle
            | Family::Hexagon
            | Family::Parallelogram
            | Family::Trapezoid
            | Family::Step
            | Family::Note
            | Family::Card
            | Family::Document => Some(Corners::Polygon),
            // A stencil draws its own corners; draw.io rounds none of them for `rounded=1`.
            Family::Ellipse | Family::DoubleEllipse | Family::Cylinder | Family::Line | Family::Waypoint | Family::Stencil => None,
        }
    }
}
