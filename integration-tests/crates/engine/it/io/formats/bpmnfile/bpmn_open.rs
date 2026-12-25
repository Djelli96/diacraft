use diacraft_doc::{CellAddr, Lookup, RowKey, SectionKey, TextPart};
use diacraft_engine::stencil::files;
use diacraft_engine::stencil::store::{self, Provider, Why, with_provider};
use diacraft_engine::{EngineError, Session, draw};
use serde_json::json;

use crate::{run, support::native_common::Dir};

const HEADER: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC" xmlns:p="http://www.omg.org/spec/DD/20100524/DI">"#;

#[test]
fn bpmndi_places_editable_bpmn_masters_with_waypoints_and_glue() {
    let dir = Dir::new();
    let path = dir.path("inspection.bpmn");
    let xml = format!(
        r#"{HEADER}<process id="p"><startEvent id="start" name="Start"><timerEventDefinition/></startEvent>
        <userTask id="task" name="Inspect" default="go"><documentation>Record the measurement</documentation></userTask>
        <sequenceFlow id="go" sourceRef="start" targetRef="task" name="Continue"/></process>
        <d:BPMNDiagram><d:BPMNPlane bpmnElement="p">
          <d:BPMNShape bpmnElement="start"><c:Bounds x="24" y="108" width="24" height="24"/></d:BPMNShape>
          <d:BPMNShape bpmnElement="task"><c:Bounds x="144" y="96" width="96" height="48"/></d:BPMNShape>
          <d:BPMNEdge bpmnElement="go"><p:waypoint x="48" y="120"/><p:waypoint x="120" y="120"/><p:waypoint x="144" y="120"/></d:BPMNEdge>
        </d:BPMNPlane></d:BPMNDiagram></definitions>"#,
    );
    std::fs::write(&path, xml).unwrap();
    let mut s = Session::isolated();
    let open = run(&mut s, "file.open", json!({"path":path}));
    assert_eq!(open["file"]["variant"], "bpmn");
    assert!(s.path().is_none());
    assert!(!s.is_dirty());
    let doc = s.document().unwrap();
    let page = doc.page(1).unwrap();
    let task = page.shapes.get(1).unwrap();
    let master = doc.master(task.master.unwrap()).unwrap();
    assert_eq!(master.name.as_deref(), Some("Task"));
    let expected = [("BpmnTaskType", "User"), ("BpmnId", "task"), ("BpmnDocumentation", "Record the measurement")];
    for (field, value) in expected {
        let address = CellAddr::in_row("Property", None, RowKey::name(field), "Value");
        let Lookup::Found(cell) = task.sheet.lookup(&address) else { panic!("missing {field}") };
        assert_eq!(cell.value.as_ref().unwrap().text(), value);
    }
    let corners = draw::shape_corners(doc, 1, task.id).unwrap();
    let mid = ((corners[0].0 + corners[2].0) * 0.5, (corners[0].1 + corners[2].1) * 0.5);
    assert!((mid.0 - 2.25).abs() < 1e-8 && (mid.1 - 0.75).abs() < 1e-8, "{mid:?}");
    let link = page.shapes.get(2).unwrap();
    assert_eq!(link.sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap().rows.len(), 3);
    assert_eq!(page.connects.iter().map(|row| row.from_sheet).collect::<Vec<_>>(), [link.id, link.id]);
    assert_eq!(page.connects.iter().map(|row| row.to_sheet).collect::<Vec<_>>(), [page.shapes.get(0).unwrap().id, task.id]);

    let task_id = task.id;
    let connector_id = link.id;
    run(&mut s, "shape.move", json!({"page":1,"ids":[task_id],"dx":0.5,"dy":0.25}));
    let doc = s.document().unwrap();
    let page = doc.page(1).unwrap();
    let moved = page.shapes.iter().find(|shape| shape.id == connector_id).unwrap();
    let last = moved.sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap().rows.iter().last().unwrap();
    let x = last.cells.get("X").unwrap().value.as_ref().unwrap().number().unwrap();
    let width = moved.sheet.cell("Width").unwrap().value.as_ref().unwrap().number().unwrap();
    assert!((x - width).abs() < 1e-8, "{x} vs. {width}");
}

#[test]
fn a_process_without_di_has_a_layout_and_counts_unsupported_items() {
    let dir = Dir::new();
    let path = dir.path("unplaced.bpmn");
    let xml = format!(
        r#"{HEADER}<process id="p"><userTask id="a" default="g"/><endEvent id="b"/><sequenceFlow id="g" sourceRef="a" targetRef="b"/>
           <choreographyTask id="unsupported"/></process></definitions>"#,
    );
    std::fs::write(&path, xml).unwrap();
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({"path":path}));
    // The layout and the choreography's task.
    assert_eq!(opened["file"]["warning_count"], 2, "{opened}");
    let doc = s.document().unwrap();
    let page = doc.page(1).unwrap();
    let a = page.shapes.get(0).unwrap().id;
    let b = page.shapes.get(1).unwrap().id;
    let a = draw::shape_corners(doc, 1, a).unwrap();
    let b = draw::shape_corners(doc, 1, b).unwrap();
    assert!(a[1].0 < b[0].0, "{a:?} {b:?}");
    assert_eq!(page.connects.len(), 2);
    let flow = page.shapes.get(2).unwrap();
    let kind = CellAddr::in_row("Property", None, RowKey::name("BpmnConditionType"), "Value");
    let Lookup::Found(cell) = flow.sheet.lookup(&kind) else { panic!("missing condition type") };
    assert_eq!(cell.value.as_ref().unwrap().text(), "Default");
}

/// In the browser the stencil a model's shapes come from is a file that comes later: the open names what it waits for and changes nothing, and the same open is made once the file is here. A
/// stencil that could not be had is told in its own words, and not as a want of memory.
#[test]
fn in_the_browser_a_model_waits_for_the_stencil_of_its_shapes() {
    let dir = Dir::new();
    let path = dir.path("wait.bpmn");
    std::fs::write(&path, format!(r#"{HEADER}<process id="p"><task id="a" name="Check"/></process></definitions>"#)).unwrap();
    let open = |s: &mut Session| s.execute("file.open", &json!({"path": path}));
    with_provider(&Provider::fetched(), || {
        let mut s = Session::isolated();
        match open(&mut s) {
            Err(EngineError::NotLoaded { stencil, msg, .. }) => {
                assert_eq!((stencil.as_str(), msg.as_str()), ("bpmn", "BPMN Shapes is not loaded yet."))
            }
            other => panic!("{other:?}"),
        }
        assert!(s.document().is_none());
        assert_eq!(store::take_wanted().iter().map(|want| want.id.to_string()).collect::<Vec<_>>(), ["bpmn"]);
        store::supply("bpmn", files::build("bpmn").unwrap().bytes).unwrap();
        assert_eq!(open(&mut s).unwrap()["file"]["variant"], "bpmn");
        assert_eq!(s.document().unwrap().page(1).unwrap().shapes.len(), 1);
    });
    with_provider(&Provider::fetched(), || {
        store::fail("bpmn", Why::Server(404));
        let mut s = Session::isolated();
        // The first open asks for the file once more, as any command that needs a stencil does.
        let said = open(&mut s).unwrap_err().to_string();
        assert!(said.contains("BPMN Shapes") && !said.contains("memory"), "{said}");
    });
}

/// The characters of the text of each shape of the page, a group's members after the group, with nothing for a shape with no text.
fn words(s: &Session) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack: Vec<_> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().rev().collect();
    while let Some(shape) = stack.pop() {
        let parts = shape.text.iter().flat_map(|text| text.parts.iter());
        out.push(parts.filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect());
        stack.extend(shape.children.iter().rev());
    }
    out
}

/// A name that holds a carriage return, alone, at an end or in the middle, is the name of an element and of a flow in the `.odg` file too.
#[test]
fn a_name_with_a_carriage_return_is_saved_as_an_odg() {
    for name in ["&#13;&#10;", "&#13;", "&#13;&#10;Wait", "Wait&#13;", "Wait&#13;&#10;here", "Wait&#13;here"] {
        let dir = Dir::new();
        let path = dir.path("names.bpmn");
        let xml = format!(
            r#"{HEADER}<process id="p"><parallelGateway id="g" name="{name}"/><task id="t" name="{name}"/><sequenceFlow id="f" sourceRef="g" targetRef="t" name="{name}"/></process>
            <d:BPMNDiagram><d:BPMNPlane bpmnElement="p">
              <d:BPMNShape bpmnElement="g"><c:Bounds x="100" y="100" width="50" height="50"/></d:BPMNShape>
              <d:BPMNShape bpmnElement="t"><c:Bounds x="250" y="100" width="100" height="50"/></d:BPMNShape>
              <d:BPMNEdge bpmnElement="f"><p:waypoint x="150" y="125"/><p:waypoint x="250" y="125"/></d:BPMNEdge>
            </d:BPMNPlane></d:BPMNDiagram></definitions>"#,
        );
        std::fs::write(&path, xml).unwrap();
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": path }));
        let held = words(&s);
        assert!(held.iter().any(|words| words.contains('\r')), "{name}: {held:?}");
        let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("names.odg") }));
        assert_eq!(saved["checked"]["classes"], json!([]), "{name}: {saved}");
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": dir.path("names.odg") }));
        assert_eq!(words(&back), held, "{name}");
    }
}
