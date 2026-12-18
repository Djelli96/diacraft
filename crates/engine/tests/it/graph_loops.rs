//! A loop of a GraphML or a BPMN file that gives no layout: both ends are glued to the whole node, and the begin stands on the right side and the end on the top, as a relayout
//! takes them. The ends are two places, so the line has a length and its arrowhead.

use crate::support::opened::{Opened, assert_near};

const GRAPHML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<graphml xmlns="http://graphml.graphdrawing.org/xmlns"><graph id="g" edgedefault="directed"><node id="a"/><node id="b"/><edge source="b" target="a"/><edge source="a" target="a"/></graph></graphml>"#;

const BPMN: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" targetNamespace="urn:t"><process id="p" isExecutable="false"><task id="a" name="A"/>
<sequenceFlow id="f" sourceRef="a" targetRef="a"/></process></definitions>"#;

/// The ends of the last connector of `o`, and the box of the node it is glued to at both ends: the begin and the end as their distance from the right and the top middle.
fn loop_at_right_and_top(o: &Opened) {
    let id = *o.connectors().last().unwrap();
    let glue = o.glue();
    let ends: Vec<_> = glue.iter().filter(|row| row.0 == id).collect();
    assert_eq!(ends.len(), 2, "{glue:?}");
    assert_eq!(ends[0].2, ends[1].2, "both ends are glued to one node");
    assert_eq!((ends[0].3, ends[1].3), (3, 3), "to the whole of it");
    let [left, bottom, right, top] = o.bounds(ends[0].2);
    assert_near("begin x", o.num(id, "BeginX"), right);
    assert_near("begin y", o.num(id, "BeginY"), (bottom + top) / 2.0);
    assert_near("end x", o.num(id, "EndX"), (left + right) / 2.0);
    assert_near("end y", o.num(id, "EndY"), top);
    assert_eq!(o.num(id, "EndArrow"), 4.0);
}

#[test]
fn a_graphml_loop_with_no_layout_leaves_by_the_right_and_comes_back_at_the_top() {
    loop_at_right_and_top(&Opened::file("loop.graphml", GRAPHML.as_bytes()));
}

#[test]
fn a_bpmn_loop_with_no_layout_leaves_by_the_right_and_comes_back_at_the_top() {
    loop_at_right_and_top(&Opened::file("loop.bpmn", BPMN.as_bytes()));
}
