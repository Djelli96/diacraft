use crate::notes::class;
use crate::{Dash, Drawing, Outline, read};

/// A graph of one node `n` drawn by `node`, with a loop drawn by `edge`.
fn drawn(node: &str, edge: &str) -> Drawing {
    let text = format!(
        r#"<graphml xmlns:y="http://www.yworks.com/xml/graphml"><key id="ng" for="node" yfiles.type="nodegraphics"/><key id="eg" for="edge" yfiles.type="edgegraphics"/>
        <graph><node id="n"><data key="ng">{node}</data></node><edge id="e" source="n" target="n"><data key="eg">{edge}</data></edge></graph></graphml>"#
    );
    read(text.as_bytes(), 1 << 30).unwrap_or_else(|error| panic!("{error}"))
}

fn cases(found: &Drawing, class: &str) -> Vec<String> {
    found.notes.get(class).map(|noted| noted.cases.clone()).unwrap_or_default()
}

fn edge(edge: &str) -> Drawing {
    drawn(r#"<y:ShapeNode><y:Shape type="rectangle"/></y:ShapeNode>"#, edge)
}

#[test]
fn a_place_needs_both_coordinates_and_a_bad_side_is_the_usual_one() {
    let look = |geometry: &str| drawn(&format!(r#"<y:ShapeNode><y:Geometry {geometry}/><y:Shape type="diamond"/></y:ShapeNode>"#), "");
    let found = look(r#"x="1" y="-2.5" width="0" height="1e9""#);
    let geometry = found.graphs[0].nodes[0].look.unwrap().geometry.unwrap();
    assert_eq!((geometry.x, geometry.y, geometry.width, geometry.height), (1.0, -2.5, 30.0, 30.0));
    assert_eq!(cases(&found, class::VALUE_INVALID), ["width=0", "height=1e9"]);
    assert_eq!(cases(&look(r#"x="1" y="1" width="1e-300" height="0.001""#), class::VALUE_INVALID), ["width=1e-300"]);
    let found = look(r#"x="1" width="5" height="5""#);
    let look = found.graphs[0].nodes[0].look.unwrap();
    assert_eq!((look.geometry, look.outline), (None, Outline::Diamond));
    assert_eq!(look_count(&found), 0);
}

fn look_count(found: &Drawing) -> usize {
    found.notes.iter().count()
}

#[test]
fn a_proxy_is_the_look_in_use_and_a_closed_group_its_open_one() {
    let shapes = r#"<y:ShapeNode><y:Shape type="ellipse"/></y:ShapeNode><y:ShapeNode><y:Shape type="diamond"/></y:ShapeNode>"#;
    let proxy =
        |active: &str, inside: &str| drawn(&format!(r#"<y:ProxyShapeNode><y:Realizers{active}>{inside}</y:Realizers></y:ProxyShapeNode>"#), "");
    let outline = |found: &Drawing| found.graphs[0].nodes[0].look.unwrap().outline;
    assert_eq!(outline(&proxy(r#" active="1""#, shapes)), Outline::Diamond);
    assert_eq!(outline(&proxy("", shapes)), Outline::Ellipse);
    assert_eq!(cases(&proxy(r#" active="-1""#, shapes), class::VALUE_INVALID), ["active=-1"]);
    let group = |kind: &str, closed: &str, shape: &str| format!(r#"<y:{kind}><y:Shape type="{shape}"/><y:State closed="{closed}"/></y:{kind}>"#);
    let found = proxy(r#" active="0""#, &(group("GroupNode", "true", "ellipse") + &group("GroupNode", "false", "diamond")));
    assert_eq!((outline(&found), found.graphs[0].nodes[0].is_group), (Outline::Diamond, true), "the group is told by its look");
    assert_eq!(cases(&found, class::GROUP_OPENED), ["n"]);
    let found = proxy(r#" active="1""#, &(group("GroupNode", "true", "ellipse") + &group("GroupNode", "true", "diamond")));
    assert_eq!(outline(&found), Outline::Ellipse, "none is open, so the first");
    let found = proxy("", &(group("GenericGroupNode", "false", "ellipse") + &group("GenericGroupNode", "true", "ellipse")));
    assert!(found.graphs[0].nodes[0].is_group && look_count(&found) == 0, "{:?}", found.notes);
}

#[test]
fn an_empty_proxy_is_a_box_and_no_failure() {
    for proxy in ["<y:ProxyAutoBoundsNode/>", "<y:ProxyAutoBoundsNode><y:Realizers active=\"0\"/></y:ProxyAutoBoundsNode>"] {
        let found = drawn(proxy, "");
        assert_eq!(found.graphs[0].nodes[0].look.unwrap().outline, Outline::Box);
        assert_eq!(cases(&found, class::SHAPE_APPROXIMATED), ["ProxyAutoBoundsNode"]);
    }
}

#[test]
fn a_line_is_hidden_by_its_colour_flag_or_by_no_width() {
    let line = |style: &str| {
        let found = edge(&format!("<y:PolyLineEdge><y:LineStyle {style}/></y:PolyLineEdge>"));
        let line = found.graphs[0].edges[0].look.as_ref().unwrap().line;
        (line.dash, line.width, found)
    };
    assert_eq!(line(r#"hasColor="false" width="2""#).0, None);
    assert_eq!(line(r#"width="0""#).0, None);
    assert_eq!((line(r#"type="dotted" width="2.5""#).0, line(r#"type="dotted" width="2.5""#).1), (Some(Dash::Dotted), 2.5));
    let (dash, width, found) = line(r##"type="wavy" width="-1" color="#12""##);
    assert_eq!((dash, width), (Some(Dash::Solid), 1.0));
    assert_eq!(cases(&found, class::VALUE_INVALID), ["type=wavy", "width=-1", "color=#12"]);
}

#[test]
fn a_path_is_read_point_by_point_and_a_curve_is_counted() {
    let path = r#"<y:Path sx="1" sy="2" ty="x"><y:Point x="3" y="4"/><y:Point x="5"/><y:Point x="6" y="7"/></y:Path>"#;
    let found = edge(&format!(r#"<y:PolyLineEdge>{path}<y:BendStyle smoothed="true"/></y:PolyLineEdge>"#));
    let look = found.graphs[0].edges[0].look.as_ref().unwrap();
    let read = look.path.as_ref().unwrap();
    assert_eq!((read.source, read.target, read.points.as_slice()), ((1.0, 2.0), (0.0, 0.0), &[(3.0, 4.0), (6.0, 7.0)][..]));
    assert_eq!((look.marks, cases(&found, class::VALUE_INVALID)), (None, vec!["ty=x".to_owned()]));
    assert_eq!(cases(&found, class::EDGE_CURVE_APPROXIMATED), ["PolyLineEdge"]);
    let straight = edge(r#"<y:PolyLineEdge><y:Path/><y:BendStyle smoothed="true"/></y:PolyLineEdge>"#);
    assert_eq!(look_count(&straight), 0, "a line with no bend has none to round");
    assert_eq!(cases(&edge("<y:ArcEdge/>"), class::EDGE_CURVE_APPROXIMATED), ["ArcEdge"]);
    assert_eq!(cases(&edge(r#"<y:GenericEdge configuration="x.y"/>"#), class::SHAPE_APPROXIMATED), ["x.y"]);
    assert_eq!(cases(&edge("<y:NewEdge/>"), class::SHAPE_APPROXIMATED), ["NewEdge"]);
}
