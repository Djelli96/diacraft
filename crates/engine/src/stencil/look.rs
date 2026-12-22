//! What a one-dimensional master looks like: its line ends, its pattern and its route (`docs/editing-commands.md`, "DiaCraft's own stencils, second batch").
//!
//! A connector master used to be one fixed thing, a line with a solid arrowhead at its end (the Gane-Sarson Data Flow). It is now data: a [`ConnectorLook`] says which end sits at
//! the begin and at the end, the line pattern (and whether the master guards it, as BPMN's flows do), the route and the weight. The cells go on the **master's** shape, and an instance
//! inherits them (an instance holds only what differs), so a drop writes none of them.
#![allow(dead_code, reason = "the vocabulary a connector master is written in (STENCIL2): a variant is used when the family that needs it lands")]

use diacraft_doc::{Cell, Value};

use super::{number_text, plain};
