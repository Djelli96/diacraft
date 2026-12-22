//! The tree of More Shapes: the folders the built-in stencils stand in, kept here and by stable ids (ours: `docs/editing-commands.md`). A stencil's
//! registration names its folder ([`StencilSpec::folder`](super::StencilSpec)), so each folder's id and name are written once. `stencil.list` answers both the category (the folder at the
//! top, as it always did) and `category_path`, the folders from the category down to the stencil's own. **A stencil may stand in more folders** (ours:
//! [`StencilSpec::also_in`](super::StencilSpec)): it is one stencil by any path, listed once in `stencil.list` (`also_paths`), searched once and opened once.
//!
//! **Only documented places.** The categories are the ones a public page and a published screenshot give, and the drawing aids' category has DiaCraft's
//! own name and stands last in the menu ("the app's extras category last"). The folders the 0.2.6 stencil batches share are written
//! here before their stencils ship. **A folder is named by a listing only when a stencil under it is**: a folder with none shows nowhere, whatever is written here. A deeper folder is a [`Folder`] with
//! a parent.
//!
//! A stencil file is filed nowhere: it has no folder.

use serde_json::{Value, json};

use super::family::FAMILIES;
use super::names;
    pub last: bool,
    pub fn path(&'static self) -> Vec<&'static Folder> {
    pub fn category(&'static self) -> &'static Folder {
        self.path().first().copied().unwrap_or(self)
    }
}

/// Business.
pub static BUSINESS: Folder = Folder::top("business");
/// Business > Business Process, where the reference lists Arrow Shapes besides Flowchart.
pub static BUSINESS_PROCESS: Folder =
    Folder { id: "business-process", name: names::folder("business-process"), parent: Some(&BUSINESS), last: false };
/// Flowchart.
pub static FLOWCHART: Folder = Folder::top("flowchart");
/// General.
pub static GENERAL: Folder = Folder::top("general");
/// Network.
pub static NETWORK: Folder = Folder::top("network");
/// Software and Database.
pub static SOFTWARE: Folder = Folder::top("software-database");
/// Drawing Aids, the category of the drawing aids, last in the menu. No stencil stands in it yet, so no listing names it.
pub static DRAWING_AIDS: Folder = Folder { id: "drawing-aids", name: names::folder("drawing-aids"), parent: None, last: true };
/// Engineering.
pub static ENGINEERING: Folder = Folder::top("engineering");
/// Icons.
pub static ICONS: Folder = Folder::top("icons");
/// Infographics.
pub static INFOGRAPHICS: Folder = Folder::top("infographics");
/// Maps and Floor Plans.
pub static MAPS: Folder = Folder::top("maps-floor-plans");
/// Schedule.
pub static SCHEDULE: Folder = Folder::top("schedule");
/// Business > Organization Chart.
pub static ORG_CHART: Folder = Folder { id: "org-chart", name: names::folder("org-chart"), parent: Some(&BUSINESS), last: false };
/// Business > Brainstorming.
pub static BRAINSTORMING: Folder = Folder { id: "brainstorming", name: names::folder("brainstorming"), parent: Some(&BUSINESS), last: false };
/// Business > Charts and Graphs.
pub static CHARTS_GRAPHS: Folder = Folder { id: "charts-graphs", name: names::folder("charts-graphs"), parent: Some(&BUSINESS), last: false };
/// Business > Drill-down Diagram.
pub static DRILL_DOWN: Folder = Folder { id: "drill-down-diagram", name: names::folder("drill-down-diagram"), parent: Some(&BUSINESS), last: false };
/// Software and Database > Database.
pub static DATABASE: Folder = Folder { id: "database", name: names::folder("database"), parent: Some(&SOFTWARE), last: false };
/// Software and Database > Software.
pub static SOFTWARE_SOFTWARE: Folder = Folder { id: "software", name: names::folder("software"), parent: Some(&SOFTWARE), last: false };
/// Software and Database > Web Diagram.
pub static WEB_DIAGRAM: Folder = Folder { id: "web-diagram", name: names::folder("web-diagram"), parent: Some(&SOFTWARE), last: false };
/// Software and Database > Wireframe.
pub static WIREFRAME: Folder = Folder { id: "wireframe", name: names::folder("wireframe"), parent: Some(&SOFTWARE), last: false };
/// Maps and Floor Plans > Building Plan.
pub static BUILDING_PLAN: Folder = Folder { id: "building-plan", name: names::folder("building-plan"), parent: Some(&MAPS), last: false };
/// Maps and Floor Plans > Map.
pub static MAP: Folder = Folder { id: "map", name: names::folder("map"), parent: Some(&MAPS), last: false };
/// Engineering > Electrical Engineering.
pub static ELECTRICAL: Folder =
    Folder { id: "electrical-engineering", name: names::folder("electrical-engineering"), parent: Some(&ENGINEERING), last: false };
/// Engineering > Mechanical Engineering.
pub static MECHANICAL: Folder =
    Folder { id: "mechanical-engineering", name: names::folder("mechanical-engineering"), parent: Some(&ENGINEERING), last: false };
/// Engineering > Process Engineering.
pub static PROCESS: Folder =
/// Every folder written here: those of the first batches and the ones the 0.2.6 stencil batches share, by id. A family's own are in its table ([`all`]).
pub(super) fn by_id(id: &str) -> Option<&'static Folder> {
pub(super) fn path_json(folder: &'static Folder) -> Value {
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::collections::BTreeSet;

    use super::*;
    use crate::stencil::registered;
    /// The folders the 0.2.6 stencil batches share are written once, each with the name and the parent it has.
}
