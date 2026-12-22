/// A pair of lengths along x and along y, each given or left alone, in drawing units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pair {
    pub x: Option<f64>,
    pub y: Option<f64>,
}

/// What a call changes of a page's routing: each setting that is set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RoutingChange {
    pub style: Option<RouteStyle>,
    pub separate: Option<Separate>,
    pub overlap: Option<Overlap>,
    pub appearance: Option<Appearance>,
    pub plow: Option<bool>,
    pub split: Option<bool>,
    pub between_shapes: Pair,
    pub shape_size: Pair,
    pub connector_to_connector: Pair,
    pub connector_to_shape: Pair,
}

impl RoutingChange {
    /// Whether it changes nothing: no setting is set.
