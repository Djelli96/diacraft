//! Schedule template variants from the clean schedule specification.

use super::{METRIC_PAGE, PageSpec, TemplateSpec, US_PAGE, layer, metric, mm, us};

pub(super) const TEMPLATES: &[TemplateSpec] = &[
    TemplateSpec {
        id: "calendar",
        name: "Calendar",
        category: "Schedule",
        description: "Day, week, month and year calendars with appointments and events.",
        first: metric("NEW_CALNDR_M", &["calendar"], PageSpec { theme: Some(("fernwood", 0, 0)), avenue: (mm(9.525), mm(9.525)), ..METRIC_PAGE }),
        second: Some(us("NEW_CALNDR_U", &["calendar"], PageSpec { theme: Some(("fernwood", 0, 0)), ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "gantt_chart",
        name: "Gantt Chart",
        category: "Schedule",
        description: "Schedule tasks on a time axis and show their dependencies.",
        first: metric("NEW_GANTT_M", &["gantt"], PageSpec { theme: Some(("fernwood", 0, 0)), layers: &[layer("Gantt")], ..METRIC_PAGE }),
        second: Some(us("NEW_GANTT_U", &["gantt"], PageSpec { theme: Some(("fernwood", 0, 0)), layers: &[layer("Gantt")], ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "pert_chart",
        name: "PERT Chart",
        category: "Schedule",
        description: "A PERT chart of tasks and their dependencies, laid out as a tree from left to right.",
        first: metric("PERT_M", &["pert"], PageSpec { theme: Some(("cinderglow", 1, 1)), route: 8, ..METRIC_PAGE }),
        second: Some(us("PERT_U", &["pert"], PageSpec { theme: Some(("cinderglow", 1, 1)), route: 8, ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "timeline",
        name: "Timeline",
        category: "Schedule",
        description: "A timeline of milestones, intervals and events over a period.",
        first: metric("TIMELN_M", &["timeline"], PageSpec { theme: Some(("tidepool", 0, 0)), ..METRIC_PAGE }),
        second: Some(us("TIMELN_U", &["timeline"], PageSpec { theme: Some(("tidepool", 0, 0)), ..US_PAGE })),
        seed: None,
    },
];
