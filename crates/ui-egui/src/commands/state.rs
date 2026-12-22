use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
            "delta": d.delta,
            "sized": d.sized,
            "turned": d.turned,
            "corners": d.corners,
            "guideAt": d.guide_at,
            "snap": d.snap,
    // The desktop's recovery copies: the minutes between them (0: off), how many the list holds and whether its card is open; the browser has none.
    #[cfg(not(target_arch = "wasm32"))]
        // Where the page is on the screen, in points (left, top, width, height), and points to a paper inch: what a client needs to aim
        // a drag at a place of the page.
