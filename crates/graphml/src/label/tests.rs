use crate::notes::class;
use crate::{Align, Drawing, Label, Level, MAX_LABEL_CHARS, read};

fn file(labels: &str) -> Drawing {
    let text = format!(
        r#"<graphml xmlns:y="http://www.yworks.com/xml/graphml"><key id="ng" for="node" yfiles.type="nodegraphics"/>
        <graph><node id="n"><data key="ng"><y:ShapeNode>{labels}<y:Shape type="ellipse"/></y:ShapeNode></data></node></graph></graphml>"#
    );
    read(text.as_bytes(), 1 << 30).unwrap_or_else(|error| panic!("{error}"))
}

fn label(attributes: &str) -> (Label, Drawing) {
    let found = file(&format!("<y:NodeLabel {attributes}>x</y:NodeLabel>"));
    (found.graphs[0].nodes[0].label.clone().unwrap(), found)
}

fn cases(found: &Drawing, class: &str) -> Vec<String> {
    found.notes.get(class).map(|noted| noted.cases.clone()).unwrap_or_default()
}

#[test]
fn a_place_inside_the_node_sets_the_level_and_the_side_unless_the_label_has_one() {
    let place = |attributes: &str| (label(attributes).0.align, label(attributes).0.level);
    assert_eq!(place(""), (Align::Centre, None));
    assert_eq!(place(r#"modelPosition="tl""#), (Align::Left, Some(Level::Top)));
    assert_eq!(place(r#"modelName="internal" modelPosition="br" alignment="center""#), (Align::Centre, Some(Level::Bottom)));
    assert_eq!(place(r#"modelName="internal" modelPosition="c""#), (Align::Centre, Some(Level::Middle)));
    assert_eq!(place(r#"modelName="custom" modelPosition="x" alignment="right""#), (Align::Right, None));
    assert!(label(r#"modelName="custom""#).1.notes.get(class::LABEL_MOVED).is_none());
    // With no box of its own, a label that stands outside its node is drawn inside.
    for outside in ["sides", "corners", "eight_pos", "sandwich", "free", "anywhere"] {
        assert_eq!(cases(&label(&format!(r#"modelName="{outside}" modelPosition="n""#)).1, class::LABEL_MOVED), ["n"], "{outside}");
    }
}

/// A label the file places freely or beside its node is where its own box is: the box's corner is measured from the node's.
#[test]
fn a_label_stands_where_its_box_is_unless_that_is_the_middle_of_the_node() {
    let middle = |model: &str, [x, y]: [f64; 2]| {
        let found = file(&format!(
            r#"<y:Geometry x="100" y="100" width="40" height="20"/><y:NodeLabel modelName="{model}" x="{x}" y="{y}" width="60" height="10">x</y:NodeLabel>"#
        ));
        assert!(found.notes.get(class::LABEL_MOVED).is_none(), "{model}");
        found.graphs[0].nodes[0].label.as_ref().unwrap().middle
    };
    for model in ["custom", "sides", "free"] {
        assert_eq!(middle(model, [-10.0, 24.0]), Some((0.0, 19.0)), "{model}: under the node");
        assert_eq!(middle(model, [-9.5, 5.5]), None, "{model}: in the middle");
    }
    assert_eq!(middle("internal", [-10.0, 24.0]), None, "an inside place is the word's");
}

#[test]
fn a_label_is_broken_at_the_width_of_its_node_only_when_the_file_sizes_it_so() {
    for (policy, wraps) in [("content", false), ("node_height", false), ("node_width", true), ("node_size", true)] {
        assert_eq!(label(&format!(r#"autoSizePolicy="{policy}""#)).0.wraps, wraps, "{policy}");
    }
    assert!(!label("").0.wraps);
}

#[test]
fn letters_are_read_and_the_names_that_stand_for_a_usual_face_are_none() {
    for usual in ["Dialog", "SansSerif", ""] {
        assert_eq!(label(&format!(r#"fontFamily="{usual}""#)).0.letters.unwrap().family, None);
    }
    let (label, found) = label(r##"fontFamily="Serif" fontSize="0" fontStyle="heavy" underlinedText="true" textColor="red" alignment="middle""##);
    let letters = label.letters.unwrap();
    assert_eq!((letters.family.as_deref(), letters.size, letters.underline), (Some("Serif"), 12.0, true));
    let mut invalid = cases(&found, class::VALUE_INVALID);
    invalid.sort();
    assert_eq!(invalid, ["alignment=middle", "fontSize=0", "fontStyle=heavy", "textColor=red"]);
}

#[test]
fn what_a_label_has_round_it_is_counted_only_when_it_is_shown() {
    let quiet = r##"hasBackgroundColor="false" backgroundColor="#FFFFFF" hasLineColor="false" lineColor="#000000" rotationAngle="360.0" icon="""##;
    assert!(label(quiet).0.background.is_none() && label(quiet).1.notes.iter().next().is_none());
    let (_, found) = label(r##"lineColor="#000000" rotationAngle="-90" icon="a.png" iconData="2" rotationangle="5""##);
    assert_eq!(cases(&found, class::LABEL_STYLE_DROPPED), ["lineColor", "rotationAngle", "icon", "iconData"]);
    assert_eq!(cases(&found, class::EXTERNAL_IGNORED), ["icon"]);
}

#[test]
fn the_text_is_the_labels_own_runs_and_a_label_of_white_space_is_none() {
    let lines = |inside: &str| file(&format!("<y:NodeLabel>{inside}</y:NodeLabel>")).graphs[0].nodes[0].label.clone().map(|label| label.lines);
    assert_eq!(lines("a &amp; <![CDATA[<b>]]>\n c<y:LabelModel/>\n  <y:ModelParameter/>\n").unwrap(), ["a & <b>", " c"]);
    assert_eq!(lines("one<y:LabelModel/>two").unwrap(), ["onetwo"], "a run that says something is kept wherever it is");
    assert_eq!(lines("\n  <y:LabelModel/>\n"), None);
    let found = file(&format!("<y:NodeLabel>{}</y:NodeLabel>", "\u{e9}".repeat(MAX_LABEL_CHARS)));
    assert!(found.notes.get(class::LABEL_CUT).is_none(), "as long as a label may be");
}

/// A label leaves out every character that could make it read as another, and a label of only those is none.
#[test]
fn a_label_holds_nothing_that_turns_text_round() {
    let lines = |inside: &str| file(&format!("<y:NodeLabel>{inside}</y:NodeLabel>")).graphs[0].nodes[0].label.clone().map(|label| label.lines);
    assert_eq!(lines("a\u{202e}b\u{2066}c").unwrap(), ["abc"]);
    assert_eq!(lines("&lt;html&gt;a\u{202e}b\u{2066}c&lt;/html&gt;").unwrap(), ["abc"]);
    assert_eq!(lines("\u{202e}\u{2066}"), None);
}

/// A node's id is what an edge names, so it keeps its characters, while its shown name leaves them out.
#[test]
fn a_node_name_keeps_its_id_characters_for_its_links_and_leaves_out_what_turns_text_round() {
    let text = "<graphml xmlns:y=\"http://www.yworks.com/xml/graphml\"><key id=\"k\" for=\"node\" attr.name=\"name\"/><graph edgedefault=\"directed\"><node id=\"a\u{202e}\"><data key=\"k\">n\u{2066}</data></node><node id=\"b\u{2066}\"/><edge source=\"a\u{202e}\" target=\"b\u{2066}\"/></graph></graphml>";
    let found = read(text.as_bytes(), 1 << 30).unwrap_or_else(|error| panic!("{error}"));
    let graph = &found.graphs[0];
    assert_eq!(graph.nodes.iter().map(|node| node.id.as_str()).collect::<Vec<_>>(), ["a\u{202e}", "b\u{2066}"]);
    assert_eq!(graph.edges.len(), 1, "the edge finds both ends");
    assert_eq!(graph.nodes[0].label.as_ref().unwrap().lines, ["n"]);
    assert_eq!(graph.nodes[1].label.as_ref().unwrap().lines, ["b"]);
}
