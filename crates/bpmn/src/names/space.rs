const DIAGRAM: &str = "http://www.omg.org/spec/BPMN/20100524/DI";
const BOUNDS: &str = "http://www.omg.org/spec/DD/20100524/DC";
const POINTS: &str = "http://www.omg.org/spec/DD/20100524/DI";

/// The namespace an element is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Space {
    Model,
    Diagram,
    Bounds,
    Points,
    /// Another program's, or none.
    Foreign,
}

impl Space {
        match uri {
            MODEL => Space::Model,
            DIAGRAM => Space::Diagram,
            BOUNDS => Space::Bounds,
            POINTS => Space::Points,
            _ => Space::Foreign,
        }
    }
}
