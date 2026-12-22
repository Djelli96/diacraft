use super::*;
use crate::stencil::find_master;

#[test]
fn the_table_is_in_the_order_of_the_ids_and_every_row_names_a_one_dimensional_master_of_its_kind() {
    assert!(LINKS.windows(2).all(|pair| pair[0].0 < pair[1].0), "sorted, no id twice");
    for &(id, link) in LINKS {
        assert_eq!(of(id), Some(link), "{id}");
        let master = find_master(id).unwrap_or_else(|| panic!("no master {id}"));
        assert!(master.is_connector(), "{id}: one-dimensional");
        match link.frame {
            // A drop gives these to a routed line.
            Frame::Thick(_) | Frame::Level(_) => assert!(!master.is_fixed_1d(), "{id}: routed"),
            // A figure draws these itself.
            Frame::Raised(_) | Frame::Aimed | Frame::Drawn => assert!(master.is_fixed_1d(), "{id}: a figure"),
            Frame::Run | Frame::Rise(_) => {}
        }
    }
    assert_eq!(of("rectangle"), None);
}
