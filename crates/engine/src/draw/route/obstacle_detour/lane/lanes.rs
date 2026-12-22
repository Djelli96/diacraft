/// The lanes of a layout, by the `ID` of the connector.
#[derive(Clone, Debug, Default)]
pub(in crate::draw) struct Lanes {
    /// The lane of each connector, on the page.
    pub(in crate::draw) lanes: HashMap<u32, Lane>,
    /// Whether a straight connector bends at its lane where one straight line would meet a shape: beside the shape on each side, and straight between. It is then set to reroute as
    /// needed, so that it keeps the bends when a shape moves (`relayout::Request::straight_bends`).
    pub(in crate::draw) bend_straight: bool,
}

impl Lanes {
    /// The lane of connector `id`.
        self.lanes.get(&id).filter(|lane| lane.corners.len() >= 2)
    }

    /// Whether connector `id` may bend though it is straight.
