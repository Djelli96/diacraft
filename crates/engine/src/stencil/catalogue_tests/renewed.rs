//! The owner's rulings of 2026-12-05, 12:15, 14:28 and 14:43 UTC: the 119 masters 0.2.5 shipped that 0.2.6 changed under their identities
//! take new ones, the next free ordinals of their series, and keep none of the old. A drop into a drawing that holds the master of 0.2.5 adds this version's master beside it, and the shapes of
//! 0.2.5 stay as they were. The table below is the spec's, so that it holds the list the catalogue renews them by.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Document, Master, RawAttrs};
use serde_json::json;

use super::*;

/// `(stencil, id, series, the ordinal 0.2.5 wrote, the BaseID written now)`: the two tables, in their order.
const CAT_R16: [(&str, &str, u16, u16, &str); 105] = [
    ("flowchart", "terminator", 2, 3, "{D1AC0002-0000-4000-8000-000000000018}"),
    ("flowchart", "data", 2, 4, "{D1AC0002-0000-4000-8000-000000000019}"),
    ("flowchart", "document", 2, 5, "{D1AC0002-0000-4000-8000-00000000001A}"),
    ("flowchart", "predefined_process", 2, 7, "{D1AC0002-0000-4000-8000-00000000001B}"),
    ("flowchart", "on_page_reference", 2, 11, "{D1AC0002-0000-4000-8000-00000000001C}"),
    ("flowchart", "off_page_reference", 2, 12, "{D1AC0002-0000-4000-8000-00000000001D}"),
    ("flowchart", "database", 2, 13, "{D1AC0002-0000-4000-8000-00000000001E}"),
    ("arrows", "arrows.bent", 5, 8, "{D1AC0005-0000-4000-8000-000000000024}"),
    ("gane-sarson", "gane-sarson.interface", 6, 1, "{D1AC0006-0000-4000-8000-000000000005}"),
    ("gane-sarson", "gane-sarson.process", 6, 2, "{D1AC0006-0000-4000-8000-000000000006}"),
    ("gane-sarson", "gane-sarson.data-store", 6, 3, "{D1AC0006-0000-4000-8000-000000000007}"),
    ("gane-sarson", "gane-sarson.data-flow", 6, 4, "{D1AC0006-0000-4000-8000-000000000008}"),
    ("cross-functional", "xfunc.swimlane", 7, 1, "{D1AC0007-0000-4000-8000-000000000008}"),
    ("cross-functional", "xfunc.separator", 7, 2, "{D1AC0007-0000-4000-8000-000000000009}"),
    ("uml-class", "uml-class.package", 9, 4, "{D1AC0009-0000-4000-8000-000000000017}"),
    ("uml-class", "uml-class.note", 9, 7, "{D1AC0009-0000-4000-8000-000000000018}"),
    ("uml-class", "uml-class.association", 9, 8, "{D1AC0009-0000-4000-8000-000000000019}"),
    ("uml-class", "uml-class.directed-association", 9, 9, "{D1AC0009-0000-4000-8000-00000000001A}"),
    ("uml-class", "uml-class.aggregation", 9, 10, "{D1AC0009-0000-4000-8000-00000000001B}"),
    ("uml-class", "uml-class.composition", 9, 11, "{D1AC0009-0000-4000-8000-00000000001C}"),
    ("uml-class", "uml-class.generalization", 9, 12, "{D1AC0009-0000-4000-8000-00000000001D}"),
    ("uml-class", "uml-class.realization", 9, 13, "{D1AC0009-0000-4000-8000-00000000001E}"),
    ("uml-class", "uml-class.dependency", 9, 14, "{D1AC0009-0000-4000-8000-00000000001F}"),
    ("uml-usecase", "uml-usecase.actor", 10, 1, "{D1AC000A-0000-4000-8000-00000000000B}"),
    ("uml-usecase", "uml-usecase.use-case", 10, 2, "{D1AC000A-0000-4000-8000-00000000000C}"),
    ("uml-usecase", "uml-usecase.subject", 10, 3, "{D1AC000A-0000-4000-8000-00000000000D}"),
    ("uml-usecase", "uml-usecase.association", 10, 5, "{D1AC000A-0000-4000-8000-00000000000E}"),
    ("uml-usecase", "uml-usecase.include", 10, 6, "{D1AC000A-0000-4000-8000-00000000000F}"),
    ("uml-usecase", "uml-usecase.extend", 10, 7, "{D1AC000A-0000-4000-8000-000000000010}"),
    ("uml-usecase", "uml-usecase.generalization", 10, 8, "{D1AC000A-0000-4000-8000-000000000011}"),
    ("uml-sequence", "uml-sequence.lifeline", 11, 1, "{D1AC000B-0000-4000-8000-000000000014}"),
    ("uml-sequence", "uml-sequence.actor-lifeline", 11, 2, "{D1AC000B-0000-4000-8000-000000000015}"),
    ("uml-sequence", "uml-sequence.activation", 11, 3, "{D1AC000B-0000-4000-8000-000000000016}"),
    ("uml-sequence", "uml-sequence.message", 11, 9, "{D1AC000B-0000-4000-8000-000000000017}"),
    ("uml-sequence", "uml-sequence.async-message", 11, 10, "{D1AC000B-0000-4000-8000-000000000018}"),
    ("uml-sequence", "uml-sequence.reply-message", 11, 11, "{D1AC000B-0000-4000-8000-000000000019}"),
    ("uml-sequence", "uml-sequence.self-message", 11, 13, "{D1AC000B-0000-4000-8000-00000000001A}"),
    ("network", "network.modem", 17, 7, "{D1AC0011-0000-4000-8000-000000000025}"),
    ("network", "network.comm-link", 17, 11, "{D1AC0011-0000-4000-8000-000000000026}"),
    ("crows-foot", "crows-foot.entity", 20, 1, "{D1AC0014-0000-4000-8000-00000000000D}"),
    ("crows-foot", "crows-foot.relationship", 20, 4, "{D1AC0014-0000-4000-8000-00000000000E}"),
    ("chen", "chen.entity", 21, 1, "{D1AC0015-0000-4000-8000-00000000000C}"),
    ("chen", "chen.relationship", 21, 2, "{D1AC0015-0000-4000-8000-00000000000D}"),
    ("chen", "chen.attribute", 21, 3, "{D1AC0015-0000-4000-8000-00000000000E}"),
    ("chen", "chen.key-attribute", 21, 4, "{D1AC0015-0000-4000-8000-00000000000F}"),
    ("chen", "chen.weak-entity", 21, 5, "{D1AC0015-0000-4000-8000-000000000010}"),
    ("chen", "chen.associative-entity", 21, 6, "{D1AC0015-0000-4000-8000-000000000011}"),
    ("chen", "chen.identifying-relationship", 21, 7, "{D1AC0015-0000-4000-8000-000000000012}"),
    ("chen", "chen.multivalued-attribute", 21, 8, "{D1AC0015-0000-4000-8000-000000000013}"),
    ("chen", "chen.derived-attribute", 21, 9, "{D1AC0015-0000-4000-8000-000000000014}"),
    ("chen", "chen.link", 21, 10, "{D1AC0015-0000-4000-8000-000000000015}"),
    ("flowchart", "multiple_documents", 2, 6, "{D1AC0002-0000-4000-8000-00000000001F}"),
    ("flowchart", "manual_input", 2, 8, "{D1AC0002-0000-4000-8000-000000000020}"),
    ("flowchart", "manual_operation", 2, 9, "{D1AC0002-0000-4000-8000-000000000021}"),
    ("flowchart", "preparation", 2, 10, "{D1AC0002-0000-4000-8000-000000000022}"),
    ("flowchart", "internal_storage", 2, 14, "{D1AC0002-0000-4000-8000-000000000023}"),
    ("flowchart", "delay", 2, 15, "{D1AC0002-0000-4000-8000-000000000024}"),
    ("flowchart", "display", 2, 16, "{D1AC0002-0000-4000-8000-000000000025}"),
    ("flowchart", "summing_junction", 2, 17, "{D1AC0002-0000-4000-8000-000000000026}"),
    ("flowchart", "or", 2, 18, "{D1AC0002-0000-4000-8000-000000000027}"),
    ("decorative", "decorative.star-8", 4, 3, "{D1AC0004-0000-4000-8000-00000000001B}"),
    ("decorative", "decorative.burst", 4, 4, "{D1AC0004-0000-4000-8000-00000000001C}"),
    ("arrows", "arrows.right", 5, 1, "{D1AC0005-0000-4000-8000-000000000025}"),
    ("arrows", "arrows.left", 5, 2, "{D1AC0005-0000-4000-8000-000000000026}"),
    ("arrows", "arrows.up", 5, 3, "{D1AC0005-0000-4000-8000-000000000027}"),
    ("arrows", "arrows.down", 5, 4, "{D1AC0005-0000-4000-8000-000000000028}"),
    ("arrows", "arrows.left-right", 5, 5, "{D1AC0005-0000-4000-8000-000000000029}"),
    ("arrows", "arrows.up-down", 5, 6, "{D1AC0005-0000-4000-8000-00000000002A}"),
    ("arrows", "arrows.four-way", 5, 7, "{D1AC0005-0000-4000-8000-00000000002B}"),
    ("uml-class", "uml-class.data-type", 9, 5, "{D1AC0009-0000-4000-8000-000000000020}"),
    ("uml-class", "uml-class.object", 9, 6, "{D1AC0009-0000-4000-8000-000000000021}"),
    ("uml-class", "uml-class.note-link", 9, 15, "{D1AC0009-0000-4000-8000-000000000022}"),
    ("uml-usecase", "uml-usecase.note", 10, 4, "{D1AC000A-0000-4000-8000-000000000012}"),
    ("uml-usecase", "uml-usecase.note-link", 10, 9, "{D1AC000A-0000-4000-8000-000000000013}"),
    ("uml-sequence", "uml-sequence.fragment", 11, 4, "{D1AC000B-0000-4000-8000-00000000001B}"),
    ("uml-sequence", "uml-sequence.destruction", 11, 5, "{D1AC000B-0000-4000-8000-00000000001C}"),
    ("uml-sequence", "uml-sequence.operand-separator", 11, 6, "{D1AC000B-0000-4000-8000-00000000001D}"),
    ("uml-sequence", "uml-sequence.interaction-use", 11, 7, "{D1AC000B-0000-4000-8000-00000000001E}"),
    ("uml-sequence", "uml-sequence.note", 11, 8, "{D1AC000B-0000-4000-8000-00000000001F}"),
    ("uml-sequence", "uml-sequence.create-message", 11, 12, "{D1AC000B-0000-4000-8000-000000000020}"),
    ("uml-sequence", "uml-sequence.note-link", 11, 14, "{D1AC000B-0000-4000-8000-000000000021}"),
    ("c4", "c4.person", 16, 1, "{D1AC0010-0000-4000-8000-00000000000D}"),
    ("c4", "c4.software-system", 16, 2, "{D1AC0010-0000-4000-8000-00000000000E}"),
    ("c4", "c4.container", 16, 3, "{D1AC0010-0000-4000-8000-00000000000F}"),
    ("c4", "c4.component", 16, 4, "{D1AC0010-0000-4000-8000-000000000010}"),
    ("c4", "c4.database-container", 16, 5, "{D1AC0010-0000-4000-8000-000000000011}"),
    ("c4", "c4.queue-container", 16, 6, "{D1AC0010-0000-4000-8000-000000000012}"),
    ("c4", "c4.boundary", 16, 7, "{D1AC0010-0000-4000-8000-000000000013}"),
    ("c4", "c4.deployment-node", 16, 8, "{D1AC0010-0000-4000-8000-000000000014}"),
    ("c4", "c4.infrastructure-node", 16, 9, "{D1AC0010-0000-4000-8000-000000000015}"),
    ("c4", "c4.title", 16, 10, "{D1AC0010-0000-4000-8000-000000000016}"),
    ("c4", "c4.key", 16, 11, "{D1AC0010-0000-4000-8000-000000000017}"),
    ("c4", "c4.relationship", 16, 12, "{D1AC0010-0000-4000-8000-000000000018}"),
    ("network", "network.cloud", 17, 4, "{D1AC0011-0000-4000-8000-000000000027}"),
    ("network", "network.load-balancer", 17, 6, "{D1AC0011-0000-4000-8000-000000000028}"),
    ("network", "network.internet", 17, 8, "{D1AC0011-0000-4000-8000-000000000029}"),
    ("network", "network.link", 17, 12, "{D1AC0011-0000-4000-8000-00000000002A}"),
    ("computers", "computers.storage", 18, 15, "{D1AC0012-0000-4000-8000-000000000029}"),
    ("crows-foot", "crows-foot.entity-with-keys", 20, 2, "{D1AC0014-0000-4000-8000-00000000000F}"),
    ("crows-foot", "crows-foot.note", 20, 3, "{D1AC0014-0000-4000-8000-000000000010}"),
    ("crows-foot", "crows-foot.one-to-one", 20, 5, "{D1AC0014-0000-4000-8000-000000000011}"),
    ("crows-foot", "crows-foot.one-to-many", 20, 6, "{D1AC0014-0000-4000-8000-000000000012}"),
    ("crows-foot", "crows-foot.many-to-many", 20, 7, "{D1AC0014-0000-4000-8000-000000000013}"),
    ("crows-foot", "crows-foot.note-link", 20, 8, "{D1AC0014-0000-4000-8000-000000000014}"),
    ("chen", "chen.total-participation", 21, 11, "{D1AC0015-0000-4000-8000-000000000016}"),
];

/// The first row of each stencil, with the size it had in 0.2.5 in millimetres, or `None` where the size did not change.
/// The `BaseID` of ordinal `at` of `series`.
fn base_id(series: u16, at: u16) -> String {
    format!("{{D1AC{series:04X}-0000-4000-8000-{at:012X}}}")
}

/// The masters of [`CAT_R16`] that 0.2.7 changed again, when it gave them other drop sizes or moved their words and redrew their figure, with the ordinal each writes now.
const CHANGED_AGAIN: [(&str, u16); 23] = [
    ("chen.link", 23),
    ("crows-foot.entity", 23),
    ("crows-foot.relationship", 21),
    ("gane-sarson.data-flow", 9),
    ("uml-class.aggregation", 35),
    ("uml-class.association", 36),
    ("uml-class.composition", 37),
    ("uml-class.dependency", 38),
    ("uml-class.directed-association", 39),
    ("uml-class.generalization", 40),
    ("uml-class.package", 47),
    ("uml-class.realization", 41),
    ("uml-sequence.actor-lifeline", 38),
    ("uml-sequence.async-message", 35),
    ("uml-sequence.message", 36),
    ("uml-sequence.reply-message", 37),
    ("uml-sequence.self-message", 34),
    ("uml-usecase.actor", 25),
    ("uml-usecase.association", 20),
    ("uml-usecase.extend", 22),
    ("uml-usecase.generalization", 23),
    ("uml-usecase.include", 24),
    ("uml-usecase.subject", 26),
];
fn written_now(id: &str, series: u16, given: &str) -> String {
/// A drawing's master that holds the `BaseID` `base`, as a drawing of 0.2.5 does, with a `UniqueID` of its own.
fn held_master(base: &str) -> Master {
/// How many of the drawing's masters hold the `BaseID` `base`.
fn count(doc: &Document, base: &str) -> usize {
fn every_master_of_cat_r16_writes_its_new_identity_and_keeps_none_of_the_old() {
/// Item 1 changed Basic Shapes' Rectangle under its identity (it holds no `ObjType`), so it writes a new one (`meta/renewed.rs`): a drop into a drawing that holds the
/// Rectangle that held `ObjType` 1, on a page of either units, adds the new master beside it and leaves the old one the drawing's own.
fn no_two_masters_write_one_identity_and_no_master_declares_a_new_ordinal() {
/// The master of 0.2.5 of the row at `at` of [`FIRST_ROWS`], as far as a drawing needs to tell it from today's: its name and its size, as a square under a series nobody has, so that no family's
fn a_drawing_that_holds_the_masters_of_0_2_5_reads_back_as_it_was_and_a_drop_adds_the_new_master_beside_each() {
            // A master 0.2.7 changed again writes its later identity (CHANGED_AGAIN).
            let new = &written_now(id, *series, new);
            // A Swimlane dropped makes the lanes of a flowchart and copies no master, so the drawing's own of 0.2.5 stays alone.
