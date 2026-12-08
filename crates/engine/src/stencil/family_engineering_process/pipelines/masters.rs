//! The descriptors, a transcription of its masters' fields M1 to M14 by `work/emit.txt` of the task's run folder.
//! They are numbers and words the spec records of each master; the figures are DiaCraft's own, written by hand in `draw.rs`, and nothing here is a picture or a formula of another program.

#![allow(clippy::approx_constant, reason = "the spec's own rounded numbers, transcribed as it writes them")]

use super::super::tables::{D101, MASTER_NAMES};
use crate::stencil::look::{ConnectorLook, LineEnd};
use crate::stencil::{MasterSpec, Outline, names};

pub(in crate::stencil) static MASTERS: [MasterSpec; 6] = [
    MasterSpec {
        id: "pe-pipelines.major-pipeline",
        name: names::in_table(&MASTER_NAMES, "pe-pipelines.major-pipeline"),
        width: 1.670472440945,
        height: 0.0,
        identity: (993, 1),
        outline: Outline::Connector(ConnectorLook { pattern: 1, weight_pt: Some(0.72), ..ConnectorLook::plain(LineEnd::None, LineEnd::None) }),
        points: &[],
        more: &D101,
    },
    MasterSpec {
        id: "pe-pipelines.major-pipeline-r",
        name: names::in_table(&MASTER_NAMES, "pe-pipelines.major-pipeline-r"),
        width: 1.670472440945,
        height: 0.0,
        identity: (993, 2),
        outline: Outline::Connector(ConnectorLook { pattern: 1, weight_pt: Some(0.72), ..ConnectorLook::plain(LineEnd::None, LineEnd::Number(2)) }),
        points: &[],
        more: &D101,
    },
    MasterSpec {
        id: "pe-pipelines.major-pipeline-l",
        name: names::in_table(&MASTER_NAMES, "pe-pipelines.major-pipeline-l"),
        width: 1.670472440945,
        height: 0.0,
        identity: (993, 3),
        outline: Outline::Connector(ConnectorLook { pattern: 1, weight_pt: Some(0.72), ..ConnectorLook::plain(LineEnd::Number(2), LineEnd::None) }),
        points: &[],
        more: &D101,
    },
    MasterSpec {
        id: "pe-pipelines.minor-pipeline",
        name: names::in_table(&MASTER_NAMES, "pe-pipelines.minor-pipeline"),
        width: 1.670472440945,
        height: 0.0,
        identity: (993, 4),
        outline: Outline::Connector(ConnectorLook { pattern: 1, weight_pt: Some(0.75), ..ConnectorLook::plain(LineEnd::None, LineEnd::None) }),
        points: &[],
        more: &D101,
    },
    MasterSpec {
        id: "pe-pipelines.minor-pipeline-r",
        name: names::in_table(&MASTER_NAMES, "pe-pipelines.minor-pipeline-r"),
        width: 1.670472440945,
        height: 0.0,
        identity: (993, 5),
        outline: Outline::Connector(ConnectorLook { pattern: 1, weight_pt: Some(0.75), ..ConnectorLook::plain(LineEnd::None, LineEnd::Number(2)) }),
        points: &[],
        more: &D101,
    },
    MasterSpec {
        id: "pe-pipelines.minor-pipeline-l",
        name: names::in_table(&MASTER_NAMES, "pe-pipelines.minor-pipeline-l"),
        width: 1.670472440945,
        height: 0.0,
        identity: (993, 6),
        outline: Outline::Connector(ConnectorLook { pattern: 1, weight_pt: Some(0.75), ..ConnectorLook::plain(LineEnd::Number(2), LineEnd::None) }),
        points: &[],
        more: &D101,
    },
];
