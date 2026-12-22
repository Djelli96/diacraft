use super::*;

#[test]
fn the_words_of_a_port_constraint_are_looked_for_anywhere_and_none_or_all_is_no_constraint() {
    assert_eq!(port_sides("eastwest"), EAST | WEST);
    assert_eq!(port_sides("north"), NORTH);
    assert_eq!(port_sides("northsouth"), NORTH | SOUTH);
    assert_eq!(port_sides("xxsouthxx"), SOUTH);
    assert_eq!(port_sides("northsoutheastwest"), 0, "all four allow every side");
    assert_eq!(port_sides("diagonal"), 0);
    assert_eq!(port_sides(""), 0);
    assert_eq!(port_sides("NORTH"), 0, "case counts");
    // Only the first characters are looked at.
    let far = format!("{}north", "x".repeat(MOST_CONSTRAINT_CHARS));
    assert_eq!(port_sides(&far), 0);
    assert_eq!(port_sides(&"\u{e9}".repeat(10_000)), 0, "a cut at a character boundary");
}
