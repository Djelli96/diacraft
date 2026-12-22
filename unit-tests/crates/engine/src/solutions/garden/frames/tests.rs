use super::plant_shares;

#[test]
fn the_members_of_a_plant_take_the_shares_of_the_design() {
    assert_eq!(plant_shares(0, 3), (0.5, 0.5, 1.0, 1.0));
    assert_eq!(plant_shares(1, 3), (0.5, 0.5, 0.6, 0.6));
    assert_eq!(plant_shares(2, 3), (0.5, 0.2, 1.0, 0.4));
}
