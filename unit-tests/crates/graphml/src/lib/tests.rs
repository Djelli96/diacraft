//! The reader held to the limits and the hostile files of the specification. What a file becomes is held by the engine's tests.

use std::fmt::Write as _;

use super::notes::class;
use super::{
    Drawing, Error, ErrorKind, MAX_EDGES, MAX_FILE_BYTES, MAX_GRAPHS, MAX_LABEL_CHARS, MAX_NODES, MAX_POINTS_EACH, MAX_ROWS, MAX_VALUE_BYTES, Value,
    read,
};

const HEAD: &str =
    r#"<?xml version="1.0" encoding="UTF-8"?><graphml xmlns="http://graphml.graphdrawing.org/xmlns" xmlns:y="http://www.yworks.com/xml/graphml">"#;

/// More than any file here needs.
const ROOM: usize = 2 << 30;

fn file(body: &str) -> Result<Drawing, Error> {
    read(format!("{HEAD}{body}</graphml>").as_bytes(), ROOM)
}

fn graph(body: &str) -> Result<Drawing, Error> {
    file(&format!(
        r#"<key id="ng" for="node" yfiles.type="nodegraphics"/><key id="eg" for="edge" yfiles.type="edgegraphics"/><key id="s" for="all" attr.name="s"/><graph edgedefault="directed">{body}</graph>"#
    ))
}

#[track_caller]
fn too_large(found: Result<Drawing, Error>, words: &str) {
    let error = found.err().unwrap_or_else(|| panic!("the file is read"));
    assert_eq!(error.kind, ErrorKind::TooLarge, "{error}");
    assert!(error.words.contains(words), "{error}");
}

fn many(count: usize, one: impl Fn(usize) -> String) -> String {
    (0..count).map(one).collect()
}

fn nested(levels: usize) -> String {
    let open = many(levels, |at| format!(r#"<node id="n{at}"><graph edgedefault="directed">"#));
    format!("{open}<node id=\"last\"/>{}", "</graph></node>".repeat(levels))
}

#[test]
fn graphs_inside_graphs_open_to_a_level_and_are_refused_past_it() {
    let found = graph(&nested(16)).unwrap();
    assert_eq!(found.graphs[0].nodes.len(), 17);
    assert_eq!(found.notes.get(class::NESTING_UNFRAMED).unwrap().count, 16);
    too_large(graph(&nested(33)), "levels of graphs inside each other");
    too_large(graph(&nested(300)), "levels");
    too_large(graph(&format!("<node id=\"a\">{}{}</node>", "<port name=\"p\">".repeat(5_000), "</port>".repeat(5_000))), "levels of elements");
}

#[test]
fn counts_open_to_their_limit_and_are_refused_past_it() {
    let nodes = |count| many(count, |at| format!("<node id=\"n{at}\"/>"));
    assert_eq!(graph(&nodes(MAX_NODES)).unwrap().graphs[0].nodes.len(), MAX_NODES);
    too_large(graph(&nodes(MAX_NODES + 1)), "nodes");
    too_large(graph(&nodes(100_001)), "nodes");
    let edges = |count| format!("<node id=\"a\"/><node id=\"b\"/>{}", r#"<edge source="a" target="b"/>"#.repeat(count));
    assert_eq!(graph(&edges(MAX_EDGES)).unwrap().graphs[0].edges.len(), MAX_EDGES);
    too_large(graph(&edges(MAX_EDGES + 1)), "edges");
    let keys = |count| format!("{}<graph/>", many(count, |at| format!("<key id=\"k{at}\"/>")));
    assert!(file(&keys(2_048)).is_ok());
    too_large(file(&keys(65_537)), "keys");
    assert_eq!(file(&"<graph/>".repeat(MAX_GRAPHS)).unwrap().graphs.len(), MAX_GRAPHS);
    too_large(file(&"<graph/>".repeat(1_025)), "graphs");
}

#[test]
fn a_long_value_and_a_long_label_are_cut_and_counted() {
    let long = "\u{e9}".repeat(750_000);
    let found = graph(&format!(
        r#"<node id="a"><data key="s">{long}</data><data key="ng"><y:ShapeNode><y:NodeLabel>{long}</y:NodeLabel><y:Shape type="ellipse"/></y:ShapeNode></data></node>"#
    ))
    .unwrap();
    let node = &found.graphs[0].nodes[0];
    let Value::Text(text) = &node.values[0].value else { panic!("{:?}", node.values) };
    assert!((64 << 10..=MAX_VALUE_BYTES).contains(&text.len()) && text.len() > MAX_VALUE_BYTES - 4);
    assert_eq!(node.label.as_ref().unwrap().lines[0].chars().count(), MAX_LABEL_CHARS);
    for class in [class::DATA_CUT, class::LABEL_CUT] {
        assert_eq!(found.notes.get(class).unwrap().count, 1, "{class}");
    }
}

/// The texts of the defaults are counted for every node before any is held.
#[test]
fn defaults_are_paid_for_by_every_node_that_takes_them() {
    let keys = many(2, |at| format!(r#"<key id="k{at}" for="node"><default>{}</default></key>"#, "x".repeat(65_000)));
    let nodes = many(MAX_NODES, |at| format!("<node id=\"n{at}\"/>"));
    too_large(file(&format!("{keys}<graph>{nodes}</graph>")), "bytes of text");
    let keys = many(64, |at| format!(r#"<key id="k{at}" for="node"><default>1</default></key>"#));
    too_large(file(&format!("{keys}<graph>{nodes}</graph>")), "data values");
}

#[test]
fn a_shape_holds_so_many_values_and_the_rest_are_counted() {
    let keys = many(600, |at| format!(r#"<key id="k{at}" for="node"><default>{at}</default></key>"#));
    let found = file(&format!("{keys}<graph><node id=\"a\"/></graph>")).unwrap();
    assert_eq!(found.graphs[0].nodes[0].values.len(), MAX_ROWS);
    assert_eq!(found.notes.get(class::DATA_CUT).unwrap().count, 88);
}

#[test]
fn a_path_with_too_many_points_is_left_out_and_the_edge_is_kept() {
    let path = |count: usize| {
        let points = r#"<y:Point x="1" y="2"/>"#.repeat(count);
        graph(&format!(
            r#"<node id="a"/><edge source="a" target="a"><data key="eg"><y:PolyLineEdge><y:Path>{points}</y:Path></y:PolyLineEdge></data></edge>"#
        ))
        .unwrap()
    };
    let held = path(10_000);
    let look = held.graphs[0].edges[0].look.as_ref().unwrap();
    assert_eq!(look.path.as_ref().unwrap().points.len(), 10_000);
    let left = path(MAX_POINTS_EACH + 1);
    assert!(left.graphs[0].edges[0].look.as_ref().unwrap().path.is_none());
    assert_eq!(left.notes.get(class::VALUE_INVALID).unwrap().cases, ["Path=16385 points"]);
}

/// A file of the drawing program with as many nodes and edges as are read, each with a look of the usual size.
#[test]
fn as_many_nodes_and_edges_as_are_read_open_together_with_their_looks() {
    let mut body = String::new();
    for at in 0..MAX_NODES {
        write!(
            body,
            r##"<node id="n{at}"><data key="ng"><y:ShapeNode><y:Geometry height="30.0" width="30.0" x="{at}" y="0.0"/><y:Fill color="#FFCC00" transparent="false"/><y:BorderStyle color="#000000" raised="false" type="line" width="1.0"/><y:NodeLabel alignment="center" autoSizePolicy="content" fontFamily="Dialog" fontSize="12" fontStyle="plain" hasBackgroundColor="false" hasLineColor="false" height="18.7" horizontalTextPosition="center" iconTextGap="4" modelName="custom" textColor="#000000" verticalTextPosition="bottom" visible="true" width="20.0" x="5.0" y="5.6">n{at}<y:LabelModel><y:SmartNodeLabelModel distance="4.0"/></y:LabelModel><y:ModelParameter><y:SmartNodeLabelModelParameter labelRatioX="0.0" labelRatioY="0.0" nodeRatioX="0.0" nodeRatioY="0.0" offsetX="0.0" offsetY="0.0" upX="0.0" upY="-1.0"/></y:ModelParameter></y:NodeLabel><y:Shape type="rectangle"/></y:ShapeNode></data></node>"##
        )
        .unwrap();
    }
    for at in 0..MAX_EDGES {
        let (source, target) = (at % MAX_NODES, (at * 7 + 1) % MAX_NODES);
        write!(
            body,
            r##"<edge id="e{at}" source="n{source}" target="n{target}"><data key="eg"><y:PolyLineEdge><y:Path sx="0.0" sy="0.0" tx="0.0" ty="0.0"><y:Point x="1.0" y="2.0"/></y:Path><y:LineStyle color="#000000" type="line" width="1.0"/><y:Arrows source="none" target="standard"/><y:BendStyle smoothed="false"/></y:PolyLineEdge></data></edge>"##
        )
        .unwrap();
    }
    assert!(body.len() < MAX_FILE_BYTES, "{}", body.len());
    let found = graph(&body).unwrap();
    assert_eq!((found.graphs[0].nodes.len(), found.graphs[0].edges.len()), (MAX_NODES, MAX_EDGES));
    assert_eq!(found.notes.iter().count(), 0);
}

#[test]
fn a_file_the_memory_cannot_hold_is_refused_for_memory() {
    let body = many(1_000, |at| format!("<node id=\"n{at}\"/>"));
    let bytes = format!("{HEAD}<graph>{body}</graph></graphml>");
    for room in [0, bytes.len(), bytes.len() * 5, 1 << 20] {
        assert_eq!(read(bytes.as_bytes(), room).unwrap_err().kind, ErrorKind::OutOfMemory, "{room}");
    }
    assert!(read(bytes.as_bytes(), 8 << 20).is_ok());
    too_large(read(&vec![b' '; MAX_FILE_BYTES + 1], ROOM), "bytes");
}

/// In the reader's own words.
#[test]
fn a_refusal_says_what_is_wrong_and_where() {
    let kind = |text: &str| read(text.as_bytes(), ROOM).map(|_| ()).unwrap_err();
    for text in ["<svg/>", "<graphml xmlns=\"urn:other\"/>", "<x:graphml xmlns:x=\"http://www.yworks.com/xml/graphml\"/>", "<graphml/>"] {
        assert_eq!(kind(text).kind, ErrorKind::NotGraphml, "{text}");
    }
    let error = kind("<graphml>\n <graph><node id=\"a\">\n</graphml>");
    assert_eq!(error.kind, ErrorKind::Damaged);
    assert!(error.words.contains("line 3"), "{error}");
    let error = kind("<!DOCTYPE graphml [<!ENTITY a \"b\">]><graphml/>");
    assert!(error.kind == ErrorKind::Damaged && error.words.contains("refused"), "{error}");
}

/// The namespace says what an element is, whatever its prefix, and the three that a root may be in are the same.
#[test]
fn a_prefix_means_what_is_declared_round_it() {
    let look = r#"<L:ShapeNode><L:Geometry x="1" y="2" width="3" height="4"/><y:Geometry x="9" y="9" width="9" height="9"/><L:Shape type="ellipse"/></L:ShapeNode>"#;
    for (space, prefix) in [
        ("http://graphml.graphdrawing.org/xmlns", "g:"),
        ("http://graphml.graphdrawing.org/xmlns/graphml", "g:"),
        ("http://graphml.graphdrawing.org/xmlns", ""),
    ] {
        let colon = if prefix.is_empty() { "" } else { ":" };
        let name = prefix.trim_end_matches(':');
        let p = prefix;
        let text = format!(
            r#"<{p}graphml xmlns{colon}{name}="{space}" xmlns:y="urn:other"><{p}key id="n" for="node" yfiles.type="nodegraphics"/><{p}graph><{p}node id="a"><{p}data key="n" xmlns:L="http://www.yworks.com/xml/graphml">{look}</{p}data></{p}node><y:node id="b"/></{p}graph></{p}graphml>"#
        );
        let found = read(text.as_bytes(), ROOM).unwrap();
        let [node] = &found.graphs[0].nodes[..] else { panic!("one node: {found:?}") };
        let geometry = node.look.unwrap().geometry.unwrap();
        assert_eq!((geometry.x, geometry.y, geometry.width, geometry.height), (1.0, 2.0, 3.0, 4.0));
        assert_eq!(found.notes.iter().count(), 0, "{:?}", found.notes);
    }
}

/// A name whose prefix many elements beside it declare is looked up within a limit: each of 20,000 names is asked for its prefix among 20,000 open elements
/// that declare it (a prefix too long for the answer to be kept), 400 million steps for a file of 5 MB, and the steps grow with the square of the file.
#[test]
fn a_prefix_that_many_elements_beside_it_declare_is_looked_up_within_a_limit() {
    let prefix = "p".repeat(65);
    let declaring = many(20_000, |_| format!(r#"<{prefix}:a xmlns:{prefix}="http://www.yworks.com/xml/graphml"/>"#));
    let asking = many(20_000, |_| format!("<{prefix}:b/>"));
    too_large(graph(&format!(r#"<node id="n"><data key="ng">{declaring}{asking}</data></node>"#)), "namespace");
}
