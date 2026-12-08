//! Flowchart template variants from the clean flowchart specification.

use super::{METRIC_PAGE, PageSpec, Seed, Start, TemplateSpec, US_PAGE, inch, layer, metric, mm, us};

pub(super) const TEMPLATES: &[TemplateSpec] = &[
    TemplateSpec {
        id: "basic_flowchart",
        name: "Basic Flowchart",
        category: "Flowchart",
        description: "A flowchart of a process: steps, decisions, documents and data, joined by connectors that route left to right.",
        first: metric(
            "NEW_BASFLO_M",
            &["flowchart", "cross-functional"],
            PageSpec { theme: Some(("fernwood", 0, 0)), route: 6, avenue: (mm(15.0), mm(15.0)), margin: mm(10.0), ..METRIC_PAGE },
        ),
        second: Some(us(
            "NEW_BASFLO_U",
            &["flowchart", "cross-functional"],
            PageSpec { theme: Some(("fernwood", 0, 0)), route: 6, avenue: (inch(0.5), inch(0.5)), ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "bpmn_diagram",
        name: "BPMN Diagram",
        category: "Flowchart",
        description: "Draw business processes based on BPMN 2.0.2 with events, activities, gateways, flows, pools and lanes.",
        first: metric(
            "BPMN_M",
            &["bpmn"],
            PageSpec {
                theme: Some(("inkstone", 0, 0)),
                route: 6,
                avenue: (mm(15.0), mm(15.0)),
                margin: mm(10.0),
                layers: &[layer("Connector")],
                ..METRIC_PAGE
            },
        ),
        second: Some(us("BPMN_U", &["bpmn"], PageSpec { theme: Some(("inkstone", 0, 0)), route: 6, ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "cross_functional_flowchart",
        name: "Cross-Functional Flowchart",
        category: "Flowchart",
        description: "Arrange process steps in swimlanes to show who performs each step.",
        first: metric(
            "NEW_XFUNC_M",
            &["flowchart", "cross-functional"],
            PageSpec { theme: Some(("fernwood", 0, 0)), route: 6, avenue: (mm(15.0), mm(15.0)), margin: mm(10.0), ..METRIC_PAGE },
        ),
        second: Some(us(
            "NEW_XFUNC_U",
            &["flowchart", "cross-functional"],
            PageSpec { theme: Some(("fernwood", 0, 0)), route: 6, avenue: (inch(0.5), inch(0.5)), ..US_PAGE },
        )),
        seed: Some(Seed::Swimlanes { lanes: 3, phases: 3 }),
    },
    TemplateSpec {
        id: "idef0_diagram",
        name: "IDEF0 Diagram",
        category: "Flowchart",
        description: "Function models in the IDEF0 notation: activity boxes with their inputs, controls, outputs and mechanisms, and a title block.",
        first: metric(
            "IDEF0_M",
            &["idef0"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("inkstone", 0, 0)),
                avenue: (mm(15.0), mm(15.0)),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "IDEF0_U",
            &["idef0"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("inkstone", 0, 0)),
                route: 5,
                avenue: (inch(0.5), inch(0.5)),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "workflow_actions_conditions",
        name: "Workflow Diagram (actions and conditions)",
        category: "Flowchart",
        description: "Describe a workflow using actions, branching conditions and terminators.",
        first: metric(
            "SPW_M",
            &["workflow-actions-classic", "workflow-conditions-classic", "workflow-terminators-classic"],
            PageSpec { theme: Some(("plumline", 2, 2)), route: 6, avenue: (mm(15.0), mm(15.0)), ..METRIC_PAGE },
        ),
        second: Some(us(
            "SPW_U",
            &["workflow-actions-classic", "workflow-conditions-classic", "workflow-terminators-classic"],
            PageSpec { theme: Some(("plumline", 2, 2)), route: 6, avenue: (inch(0.5), inch(0.5)), ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "workflow_stages",
        name: "Workflow Diagram (stages)",
        category: "Flowchart",
        description: "Organize actions and decisions into stages and steps.",
        first: metric(
            "SPW2_M",
            &["workflow-actions", "workflow-conditions", "workflow-stages-steps"],
            PageSpec {
                theme: Some(("plumline", 0, 0)),
                route: 6,
                avenue: (mm(15.0), mm(15.0)),
                layers: &[layer("Flowchart"), layer("Container"), layer("Connector")],
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "SPW2_U",
            &["workflow-actions", "workflow-conditions", "workflow-stages-steps"],
            PageSpec {
                theme: Some(("plumline", 0, 0)),
                route: 6,
                avenue: (inch(0.5), inch(0.5)),
                layers: &[layer("Flowchart"), layer("Container"), layer("Connector")],
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "pin_marking",
        name: "Pin Marking",
        category: "Flowchart",
        description: "Place pins and dots on a grid.",
        first: Start {
            grid: true,
            ..metric(
                "PIN_MARKING_TEMPLATE_M",
                &["pin-marking"],
                PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, theme: Some(("inkstone", 0, 0)), ..METRIC_PAGE },
            )
        },
        second: Some(Start {
            grid: true,
            ..us(
                "PIN_MARKING_TEMPLATE_U",
                &["pin-marking"],
                PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, theme: Some(("inkstone", 0, 0)), ..US_PAGE },
            )
        }),
        seed: None,
    },
    TemplateSpec {
        id: "process_steps",
        name: "Process Steps",
        category: "Flowchart",
        description: "A row of styled process steps (numbered stages and arrows) for presenting a process at a glance.",
        first: metric("PROCESS_STEPS_M", &["arrows", "basic", "process-steps"], PageSpec { theme: Some(("inkstone", 0, 0)), ..METRIC_PAGE }),
        second: Some(us("PROCESS_STEPS_U", &["basic", "arrows", "process-steps"], PageSpec { theme: Some(("inkstone", 0, 0)), ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "sdl_diagram",
        name: "SDL Diagram",
        category: "Flowchart",
        description: "Specification and Description Language diagrams of communicating systems: states, inputs, outputs, decisions and procedures.",
        first: metric(
            "SDL_M",
            &["sdl"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("plumline", 0, 0)),
                avenue: (mm(15.0), mm(15.0)),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "SDL_U",
            &["sdl"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("plumline", 0, 0)),
                route: 1,
                avenue: (inch(0.5), inch(0.5)),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "work_flow_diagram",
        name: "Work Flow Diagram",
        category: "Flowchart",
        description: "A picture of how work moves between departments: department, object and step pictures joined by arrows.",
        first: metric(
            "WRKFME_M",
            &["arrows", "workflow-departments", "workflow-objects", "workflow-steps"],
            PageSpec { theme: Some(("tidepool", 0, 0)), route: 5, avenue: (mm(10.0), mm(10.0)), ..METRIC_PAGE },
        ),
        second: Some(us(
            "WRKFME_U",
            &["arrows", "workflow-departments", "workflow-objects", "workflow-steps"],
            PageSpec { theme: Some(("tidepool", 0, 0)), route: 5, avenue: (inch(0.5), inch(0.5)), ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "work_flow_diagram_3d",
        name: "Work Flow Diagram - 3D",
        category: "Flowchart",
        description: "The work flow diagram with three-dimensional pictures of the departments, objects and steps.",
        first: metric(
            "WRKFLO_M",
            &["arrows", "workflow-departments-3d", "workflow-objects-3d", "workflow-steps-3d"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("cinderglow", 0, 0)),
                route: 5,
                avenue: (mm(10.0), mm(10.0)),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "WRKFLO_U",
            &["arrows", "workflow-departments-3d", "workflow-objects-3d", "workflow-steps-3d"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("cinderglow", 0, 0)),
                route: 5,
                avenue: (inch(0.5), inch(0.5)),
                ..US_PAGE
            },
        )),
        seed: None,
    },
];
