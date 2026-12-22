use super::{Compass, Spot, compass_name, spot};
use crate::graph::Port;

#[test]
fn a_compass_point_is_a_place_and_any_other_name_a_port() {
    assert_eq!(spot("se", None, &[]), Spot::At(Compass::SouthEast));
    assert_eq!(spot("c", None, &[]), Spot::At(Compass::Any));
    assert_eq!(spot("_", None, &["c"]), Spot::At(Compass::Any));
    assert_eq!(spot("f1", None, &[]), Spot::Named("f1"));
    assert_eq!(spot("f1", Some("n"), &[]), Spot::Named("f1"));
    assert_eq!(spot("N", None, &[]), Spot::Named("N"), "compass points are lower case");
}

#[test]
fn a_port_called_as_a_compass_point_is_the_nodes_port() {
    assert_eq!(spot("n", None, &["n"]), Spot::Named("n"));
    assert_eq!(spot("n", Some("s"), &[]), Spot::Named("n"), "what has a point after it is a port");
    assert_eq!(compass_name("nw"), Some("nw"));
    assert_eq!(compass_name("north"), None);
}

#[test]
fn an_attribute_says_a_port_as_a_node_does() {
    assert_eq!(Port::words("p:s"), ("p", Some("s")));
    assert_eq!(Port::words("n"), ("n", None));
}
