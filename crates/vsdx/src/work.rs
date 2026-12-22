#[cfg(feature = "test-support")]
mod on {
}

#[cfg(feature = "test-support")]
pub(crate) use on::{
    ahead_abandoned, ahead_stopped, ahead_used, carry_blob_bytes, carry_copied, carry_judged, carry_part_read, carry_png_checked, carry_png_stamped,
    carry_stamped, carry_walked, comment_entry, declaration_reads, held_bytes, held_part, held_rows, id_scan, lookahead_violation, model_bytes,
    model_part, model_row, model_type, name_probe, object_bytes_copied, object_bytes_read, object_frames, object_parts, overrides, parts, rels,
    rels_parse, theme_bytes, type_rows, type_scan, waits_for_the_work_ahead, xml_events,
};
#[cfg(feature = "test-support")]
pub use on::{
    carry_bytes_copied, carry_items_judged, carry_items_stamped, carry_nodes_copied, carry_objects_walked, carry_parts_read, carry_png_bytes_checked,
    carry_png_bytes_stamped, comment_entries_read, declarations_read, held_bytes_copied, held_parts_walked, held_rows_walked, id_scans,
    lookahead_violations, model_bytes_written, model_parts_planned, model_rows_walked, model_types_decided, name_probes, object_bytes_checked,
    object_bytes_decoded, object_frames_walked, object_parts_indexed, overrides_visited, parts_visited, rels_parsed, rels_visited, reset,
    theme_bytes_hashed, trees_abandoned, trees_taken_ahead, type_rows_walked, type_scans, wait_for_the_work_ahead, works_ended_for_memory,
    xml_events_read,
};
#[cfg(not(feature = "test-support"))]
pub(crate) fn waits_for_the_work_ahead() -> bool {
    false
}
#[cfg(not(feature = "test-support"))]
pub(crate) fn ahead_used() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn ahead_abandoned(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn ahead_stopped() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn rels(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn overrides(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn parts(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn name_probe() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn declaration_reads(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn id_scan(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn theme_bytes(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn comment_entry() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn type_scan(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn held_part() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn held_rows(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn held_bytes(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn rels_parse() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn type_rows(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn model_part() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn model_row() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn model_bytes(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn model_type() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn carry_walked(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn carry_stamped(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn carry_judged(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn carry_blob_bytes(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn carry_part_read(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn carry_png_stamped(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn carry_png_checked(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn xml_events(_: u64) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn carry_copied(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn object_frames(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn object_parts(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn object_bytes_read(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn object_bytes_copied(_: usize) {}

#[cfg(feature = "test-support")]
mod kept_on {
    use std::cell::Cell;

}

#[cfg(feature = "test-support")]
pub(crate) use kept_on::{kept_copy, kept_step};
#[cfg(feature = "test-support")]
pub use kept_on::{kept_entries_copied, kept_steps};
#[cfg(not(feature = "test-support"))]
pub(crate) fn kept_step(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn kept_copy(_: usize) {}

// The walk that makes the language cells of a drawing the tag alone (`plain_languages.rs`), counted on their own: a test reads them before and after the work it measures.
#[cfg(feature = "test-support")]
mod language_on {
    use std::cell::Cell;

}

#[cfg(feature = "test-support")]
pub(crate) use language_on::{language_cell, language_sheet};
#[cfg(feature = "test-support")]
pub use language_on::{language_cells_written, language_sheets_walked};
#[cfg(not(feature = "test-support"))]
pub(crate) fn language_sheet() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn language_cell() {}

// The walk that gives the text cells of a drawing their unit (`string_units.rs`), counted on its own: a test reads the counts before and after the work it measures.
#[cfg(feature = "test-support")]
mod string_on {
    use std::cell::Cell;

}

#[cfg(feature = "test-support")]
pub(crate) use string_on::{string_sheet, string_sheet_fitted};
#[cfg(feature = "test-support")]
pub use string_on::{string_sheets_fitted, string_sheets_walked};
#[cfg(not(feature = "test-support"))]
pub(crate) fn string_sheet() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn string_sheet_fitted() {}
