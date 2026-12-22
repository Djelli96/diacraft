//! The rules are in `draw/relayout/align.rs` and `docs/editing-commands.md` ("Auto Align, and Auto Align & Space").

use serde_json::{Value, json};

use super::CommandSpec;
use super::relayout::{has_shapes, layer_refusal, length, optional_ids, spaced_json, target_page};
use crate::Session;
pub(super) fn specs() -> Vec<CommandSpec> {
            "ids: array of whole numbers, optional, the shapes selected: each one that a connector joins to another shape is lined up with the shape its connector begins on, \
             a shape before it in the chain stays, a shape after it that is not named goes along as it is, and the loose shapes named are left \
             (default: every shape of the page that a connector joins to another shape); \
             page: whole number, optional, the id of the page. \
             A shape beside its parent is moved up or down and one over or under its parent left or right, when their boxes overlap across the link, until the middles of the two shapes are in line, whatever the connector is glued to. \
             A shape on a slant from its parent keeps its offset, and so does one more than four times the page's space from its parent when nothing is selected. \
             The children of one parent that stand in a column or a row take the line of the one on a straight link. \
             A shape that a lock or a locked layer holds stays, one that would come to lie on another keeps its offset, and with the page's AvoidPageBreaks on none is left across a page break. \
             A call that moves nothing is no undo step, and one whose every shape is on a locked layer fails",
            "ids: array of whole numbers, optional, the shapes selected, as `shape.autoalign` and `shape.autospace` take them, but a selection that no connector joins is left \
             (default: every shape of the page that a connector joins to another shape); \
             horizontal: number, optional, paper inches, the space between a shape and the one before it across the page (default: the page's AvenueSizeX); \
             vertical: number, optional, the space between a shape and the one before it up and down (default: AvenueSizeY); \
             page: whole number, optional, the id of the page. \
             The shapes are lined up as `shape.autoalign` does it and each is put one space from the shape its connector comes from, along the connector, in one undo step: a shape on a slant is put one space along both axes, \
             with nothing selected a gap of more than four spaces is kept, and with a selection each shape selected is put one space from its parent however long the link. \
             The answer is that of `shape.autospace`, with no columns and no rows. \
             A call that moves nothing is no undo step, and one whose every shape is on a locked layer fails",
