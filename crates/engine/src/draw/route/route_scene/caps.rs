
/// What a scene reads at most (the numbers above; a test gives smaller ones to see each cap met).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Caps {
    /// False for a scene that only supplies obstacles.
    pub read_wires: bool,
    pub shapes: usize,
    pub lines: usize,
    pub route_rows: usize,
    pub rows_each: usize,
    pub connect_rows: usize,
}

impl Default for Caps {
    fn default() -> Caps {
        Caps {
            read_wires: true,
            shapes: MAX_SCENE_SHAPES,
            lines: MAX_SCENE_LINES,
            route_rows: MAX_SCENE_ROUTE_ROWS,
            rows_each: MAX_SCENE_ROWS_EACH,
            connect_rows: MAX_SCENE_CONNECT_ROWS,
        }
    }
}

