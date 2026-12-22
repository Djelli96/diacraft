use super::*;

#[test]
fn a_selection_past_one_calls_ids_goes_in_calls_that_hold_every_shape_once_in_order() {
    let ids: Vec<u32> = (0..10_000).collect();
    let calls = reverse_calls(&ids, 7);
    assert_eq!(calls.len(), 3);
    let sizes: Vec<usize> = calls.iter().map(|c| c["ids"].as_array().map_or(0, Vec::len)).collect();
    assert_eq!(sizes, [4_096, 4_096, 1_808]);
    let again: Vec<u64> = calls.iter().flat_map(|c| c["ids"].as_array().cloned().unwrap_or_default()).filter_map(|v| v.as_u64()).collect();
    assert_eq!(again, (0..10_000_u64).collect::<Vec<_>>());
    assert!(calls.iter().all(|c| c["page"] == 7));
    assert_eq!(reverse_calls(&ids[..1], 1).len(), 1, "one shape is one call");
    assert!(reverse_calls(&[], 1).is_empty(), "no shape, no call");
}
