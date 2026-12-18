//! Files made of the elements of the format: each byte is a step of a recipe, which is always well-formed XML.

/// A step: an element that the steps after it go inside, or text and elements that are whole.
enum Step {
    Open(&'static str, &'static str),
    Whole(&'static str),
    Close,
}

use Step::{Close, Open, Whole};

const STEPS: &[Step] = &[
    Close,
    Close,
    Close,
    Open("graph", " edgedefault=\"directed\""),
    Open("graph", " id=\"G\" edgedefault=\"undirected\""),
    Open("node", " id=\"a\""),
    Open("node", " id=\"b\""),
    Open("node", " id=\"c\" yfiles.foldertype=\"group\""),
    Open("node", " id=\"d\" yfiles.foldertype=\"folder\""),
    Open("node", ""),
    Whole("<node id=\"e\"/>"),
    Whole("<node id=\"f\"/>"),
    Open("edge", " source=\"a\" target=\"b\""),
    Open("edge", " source=\"b\" target=\"b\" directed=\"false\""),
    Open("edge", " source=\"c\" target=\"e\" sourceport=\"p\""),
    Open("edge", " source=\"a\" target=\"nobody\""),
    Open("hyperedge", " id=\"h\""),
    Whole("<endpoint node=\"a\" type=\"in\"/>"),
    Whole("<endpoint node=\"b\" type=\"out\"/>"),
    Open("port", " name=\"p\""),
    Open("data", " key=\"ng\""),
    Open("data", " key=\"eg\""),
    Open("data", " key=\"t\""),
    Open("data", " key=\"n\""),
    Open("data", " key=\"nokey\""),
    Open("y:ShapeNode", ""),
    Open("y:GroupNode", ""),
    Open("y:GenericNode", " configuration=\"x\""),
    Open("y:ProxyAutoBoundsNode", ""),
    Open("y:Realizers", " active=\"1\""),
    Open("y:Realizers", " active=\"-7\""),
    Open("y:PolyLineEdge", ""),
    Open("y:BezierEdge", ""),
    Open("y:Path", " sx=\"1\" sy=\"-2\" tx=\"0\" ty=\"1e9\""),
    Whole("<y:Point x=\"1\" y=\"2\"/>"),
    Whole("<y:Point x=\"-720000\" y=\"720000\"/>"),
    Whole("<y:Point x=\"NaN\" y=\"2\"/>"),
    Whole("<y:Geometry x=\"0\" y=\"0\" width=\"72\" height=\"36\"/>"),
    Whole("<y:Geometry x=\"-720000\" y=\"1e-300\" width=\"1e-9\" height=\"inf\"/>"),
    Whole("<y:Fill color=\"#11223344\" color2=\"#000000\" transparent=\"false\"/>"),
    Whole("<y:Fill hasColor=\"false\"/>"),
    Whole("<y:BorderStyle type=\"dashed\" width=\"2\" color=\"#12\"/>"),
    Whole("<y:LineStyle type=\"dotted\" width=\"0\" color=\"#FF0000\"/>"),
    Whole("<y:Arrows source=\"diamond\" target=\"crows_foot_many\"/>"),
    Whole("<y:BendStyle smoothed=\"true\"/>"),
    Whole("<y:Shape type=\"ellipse\"/>"),
    Whole("<y:Shape type=\"roundrectangle\"/>"),
    Whole("<y:Shape type=\"hexagon\"/>"),
    Whole("<y:Shape type=\"fatarrow2\"/>"),
    Whole("<y:State closed=\"true\"/>"),
    Whole("<y:State closed=\"false\"/>"),
    Open("y:NodeLabel", " modelName=\"internal\" modelPosition=\"tl\" fontSize=\"0\""),
    Open("y:NodeLabel", " visible=\"false\" rotationAngle=\"90\" icon=\"x\""),
    Open("y:EdgeLabel", " alignment=\"right\" fontStyle=\"bolditalic\""),
    Open("y:LabelModel", ""),
    Whole("&lt;html&gt;&lt;b&gt;x&lt;/b&gt;&lt;br/&gt;&amp;amp;&lt;!-- "),
    Whole("<![CDATA[<html><p>a<table><tr>]]>"),
    Whole("\n  "),
    Whole("42"),
    Whole("1e999"),
    Whole("9007199254740993"),
    Whole("true"),
    Whole("&#x202E;&#x301;\u{e9}\u{1F468}\u{200D}\u{1F469}"),
    Open("desc", ""),
    Whole("<locator href=\"x\"/>"),
    Whole("<o:other xmlns:o=\"urn:o\"><node id=\"z\"/></o:other>"),
    Whole("<unknown/>"),
    Open("key", " id=\"late\" for=\"node\" attr.name=\"label\""),
    Open("default", ""),
    Whole("<y:Resources><y:Resource id=\"1\"/></y:Resources>"),
];

const HEAD: &str = "<graphml xmlns=\"http://graphml.graphdrawing.org/xmlns\" xmlns:y=\"http://www.yworks.com/xml/graphml\">\
    <key id=\"ng\" for=\"node\" yfiles.type=\"nodegraphics\"/><key id=\"eg\" for=\"edge\" yfiles.type=\"edgegraphics\"/>\
    <key id=\"t\" for=\"all\" attr.name=\"name\"><default>usual</default></key><key id=\"n\" for=\"all\" attr.name=\"n\" attr.type=\"int\"/>";

/// The places a recipe starts at: inside the root, a graph, a node's look, a label, and an edge's look.
const STARTS: [(&str, &[&str]); 5] = [
    ("", &[]),
    ("<graph>", &["graph"]),
    ("<graph><node id=\"a\"><data key=\"ng\">", &["graph", "node", "data"]),
    ("<graph><node id=\"a\"><data key=\"ng\"><y:ShapeNode><y:NodeLabel>", &["graph", "node", "data", "y:ShapeNode", "y:NodeLabel"]),
    ("<graph><node id=\"a\"/><node id=\"b\"/><edge source=\"a\" target=\"b\"><data key=\"eg\">", &["graph", "edge", "data"]),
];

/// The file `data` is a recipe of: its first byte picks where it starts, and each byte after that is a step.
pub fn spelled(data: &[u8]) -> Vec<u8> {
    let Some((first, steps)) = data.split_first() else { return Vec::new() };
    let (start, names) = STARTS.get(usize::from(*first) % STARTS.len()).copied().unwrap_or_default();
    let mut text = format!("{HEAD}{start}");
    let mut open = names.to_vec();
    for byte in steps.iter().take(4_096) {
        match STEPS.get(usize::from(*byte) % STEPS.len()) {
            Some(Open(name, attributes)) => {
                text.push_str(&format!("<{name}{attributes}>"));
                open.push(name);
            }
            Some(Whole(whole)) => text.push_str(whole),
            Some(Close) | None => close(&mut text, &mut open),
        }
    }
    while !open.is_empty() {
        close(&mut text, &mut open);
    }
    text.push_str("</graphml>");
    text.into_bytes()
}

fn close(text: &mut String, open: &mut Vec<&'static str>) {
    if let Some(name) = open.pop() {
        text.push_str(&format!("</{name}>"));
    }
}
