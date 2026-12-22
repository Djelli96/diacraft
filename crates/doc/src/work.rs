#[cfg(feature = "test-support")]
mod on {
}

#[cfg(feature = "test-support")]
pub(crate) use on::{
    find_visit, follow_key_reads, limit_item, list_read, place_reads, resolver_built, row_table_built, rows_merge, section_examined, sections_merge,
    stamp_item,
};
#[cfg(feature = "test-support")]
pub use on::{
    finds_visited, follow_keys, limit_items, list_reads, places_read, reset, resolver_builds, row_tables_built, rows_merged, sections_examined,
    sections_merged, stamp_items,
};

#[cfg(not(feature = "test-support"))]
pub(crate) fn find_visit() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn resolver_built() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn row_table_built() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn section_examined() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn rows_merge(_rows: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn sections_merge(_sections: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn limit_item() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn stamp_item() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn place_reads(_nodes: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn follow_key_reads(_keys: usize) {}
#[cfg(not(feature = "test-support"))]
#[inline]
pub(crate) fn list_read() {}
