//! The Activity Type items convert the activity (vectors): a Task set to Collapsed Sub-Process draws, offers and holds what a Sub-Process does,
//! and a Sub-Process or a Call Activity set to Task what a Task does.

use super::menus::{SUB_PROCESS, TASK, listed, menu};
use super::*;

/// The words of `BpmnTaskType` that draw a marker.
const MARKED_TYPES: [&str; 8] = ["Service", "Receive", "Send", "User", "Script", "Manual", "Instantiating Receive", "Business Rule"];

pub(super) fn choose(s: &mut Session, id: u32, row: &str) -> Value {
    run(s, "shape.run_action", json!({ "id": id, "row": row }))
}

/// The value of a cell of a shape, named as a formula names it (`Prop.BpmnIsCollapsed`, `Actions.BoundaryCall.FlyoutChild`).
fn cell(s: &mut Session, id: u32, name: &str) -> Value {
    let page = first_page(s);
    run(s, "sheet.cell", json!({ "page": page, "id": id, "cell": name }))["value"].clone()
}

fn truth(s: &mut Session, id: u32, name: &str) -> bool {
    let value = cell(s, id, name);
    value.as_bool().unwrap_or_else(|| value.as_f64().is_some_and(|n| n != 0.0))
}

fn word(s: &mut Session, id: u32, row: &str) -> String {
    cell(s, id, &format!("Prop.{row}")).as_str().unwrap_or_default().to_owned()
}

fn item(s: &Session, id: u32, row: &str) -> draw::actions::Item {
    draw::actions::item(s.document().unwrap(), first_page(s), id, row).unwrap()
}

/// The picture of a freshly dropped `master` with these Shape Data rows set.
fn dropped(master: &str, rows: &[(&str, &str)]) -> Rendered {
    let (mut s, shape) = one(master);
    for (row, value) in rows {
        set_data(&mut s, shape, row, json!(value));
    }
    picture(&s)
}

/// The shape: a Task, Task Type > Service, Activity Type > Collapsed Sub-Process.
fn converted_task() -> (Session, u32) {
    let (mut s, shape) = one("bpmn.task");
    choose(&mut s, shape, "Service");
    choose(&mut s, shape, "CollapsedSubProcess");
    (s, shape)
}

/// Where the middle of the member `name` of a Task stands, in inches from the Task's left edge.
fn place(s: &Session, shape: u32, name: &str) -> f64 {
    member_number(s.document().unwrap(), first_page(s), shape, member_index("bpmn.task", name), "PinX").unwrap()
}

// ----: a task made a collapsed sub-process ------------------------------------------------------------------------------------------

#[test]
fn a_task_with_a_task_type_set_to_collapsed_sub_process_draws_the_plus_box_and_no_task_type_marker() {
    let (mut s, shape) = converted_task();
    assert_eq!(difference(&dropped("bpmn.sub-process", &[]), &picture(&s)), None, "it draws what a dropped Sub-Process does: the plus, and no gear");
    assert_eq!(word(&mut s, shape, "BpmnActivityType"), "Sub-Process");
    assert_eq!(word(&mut s, shape, "BpmnTaskType"), "Service", "the task type is kept");
}

/// A collapsed sub-process draws no task-type marker whatever the row holds, and a word that is neither kind draws no marker of either.
#[test]
fn only_a_task_draws_a_task_type_marker() {
    let plain_sub = dropped("bpmn.sub-process", &[]);
    let bare_task = dropped("bpmn.task", &[]);
    for kind in MARKED_TYPES {
        let sub = dropped("bpmn.task", &[("BpmnTaskType", kind), ("BpmnActivityType", "Sub-Process")]);
        assert_eq!(difference(&plain_sub, &sub), None, "{kind}: a collapsed sub-process");
        let (mut s, shape) = one("bpmn.task");
        set_data(&mut s, shape, "BpmnTaskType", json!(kind));
        run(&mut s, "sheet.set_cell", json!({ "id": shape, "cell": "Prop.BpmnActivityType", "formula": "\"Orbit\"" }));
        assert_eq!(difference(&bare_task, &picture(&s)), None, "{kind}: a word that is no activity type");
    }
}

/// The loop stands left of the plus, 0.2 inch apart, and the pair is centred.
#[test]
fn the_loop_of_a_converted_task_stands_left_of_the_plus_box() {
    let (mut s, shape) = converted_task();
    choose(&mut s, shape, "StandardLoop");
    let (loop_x, plus_x) = (place(&s, shape, "Loop"), place(&s, shape, "Collapsed"));
    assert!((loop_x - 0.4).abs() < 1e-6 && (plus_x - 0.6).abs() < 1e-6, "0.1 inch to each side of the middle: {loop_x}, {plus_x}");
}

#[test]
fn a_converted_task_offers_the_items_of_a_sub_process() {
    let (s, shape) = converted_task();
    assert_eq!(menu(&s, shape), listed(SUB_PROCESS));
    assert!(!item(&s, shape, "BoundaryCall").begins_group, "Call is in Boundary's flyout and starts no group");
}

/// Both rows, in one undo step.
#[test]
fn the_activity_type_items_write_whether_the_activity_is_collapsed_in_one_undo_step() {
    let (mut s, shape) = converted_task();
    assert!(truth(&mut s, shape, "Prop.BpmnIsCollapsed"), "the Collapsed Sub-Process item says collapsed");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(word(&mut s, shape, "BpmnActivityType"), "Task");
    assert!(!truth(&mut s, shape, "Prop.BpmnIsCollapsed"), "the one step undone takes both rows back");
    choose(&mut s, shape, "CollapsedSubProcess");
    choose(&mut s, shape, "Task");
    assert_eq!(word(&mut s, shape, "BpmnActivityType"), "Task");
    assert!(!truth(&mut s, shape, "Prop.BpmnIsCollapsed"), "the Task item says not collapsed");
    assert_eq!(word(&mut s, shape, "BpmnTaskType"), "Service", "neither item writes the task type");
}

#[test]
fn a_converted_task_set_back_to_task_shows_its_task_type_marker_and_its_own_items_again() {
    let (mut s, shape) = converted_task();
    choose(&mut s, shape, "Task");
    assert_eq!(difference(&dropped("bpmn.task", &[("BpmnTaskType", "Service")]), &picture(&s)), None, "the gear is back and the plus gone");
    assert_eq!(menu(&s, shape), listed(TASK));
}

/// The centre of each named marker, in inches from the Task's left edge (the box is 1 inch wide).
fn stands_at(s: &Session, shape: u32, markers: &[(&str, f64)]) {
    for (name, want) in markers {
        let x = place(s, shape, name);
        assert!((x - want).abs() < 1e-6, "the {name} marker stands at {want}, not {x}");
    }
}

/// The ad hoc tilde stands to the right of the plus box, and the Event boundary is dotted.
#[test]
fn a_converted_task_takes_the_ad_hoc_marker_and_the_event_border() {
    let (mut s, shape) = converted_task();
    let before = picture(&s);
    choose(&mut s, shape, "AdHoc");
    let tilde = difference(&before, &picture(&s)).expect("the ad hoc tilde shows");
    assert!(within(tilde, at::bottom_row(), 0.02), "in the bottom row: {tilde:?}");
    stands_at(&s, shape, &[("Collapsed", 0.4), ("Ad hoc", 0.6)]);
    assert_eq!(runs_along(&picture(&s), 0.375, (-0.35, 0.35)), 1, "the border is still solid");
    choose(&mut s, shape, "BoundaryEvent");
    let runs = runs_along(&picture(&s), 0.375, (-0.35, 0.35));
    assert!(runs >= 7, "the border is dotted: {runs} runs");
}

/// Loop, compensation, plus and ad hoc tilde, left to right; as a Task, the loop and the compensation marker stay.
#[test]
fn the_four_bottom_markers_stand_in_order_and_a_task_keeps_only_the_first_two() {
    let (mut s, shape) = converted_task();
    for row in ["StandardLoop", "Compensation", "AdHoc"] {
        choose(&mut s, shape, row);
    }
    stands_at(&s, shape, &[("Loop", 0.2), ("Compensation", 0.4), ("Collapsed", 0.6), ("Ad hoc", 0.8)]);
    choose(&mut s, shape, "Task");
    stands_at(&s, shape, &[("Loop", 0.4), ("Compensation", 0.6)]);
    let without_tilde = dropped("bpmn.task", &[("BpmnTaskType", "Service"), ("BpmnLoopType", "Standard"), ("BpmnIsForCompensation", "true")]);
    assert_eq!(difference(&without_tilde, &picture(&s)), None, "no plus box and no tilde are drawn on a Task");
    assert!(item(&s, shape, "Compensation").checked, "Compensation is still ticked");
    assert!(truth(&mut s, shape, "Prop.BpmnAdHoc"), "the Ad-Hoc row keeps its word");
}

/// A Task draws no ad hoc tilde, whatever `BpmnAdHoc` holds; made a sub-process again it draws it.
#[test]
fn a_task_draws_no_ad_hoc_tilde_and_keeps_the_word_for_a_sub_process() {
    for master in ["bpmn.task", "bpmn.sub-process", "bpmn.call-activity"] {
        let (mut s, shape) = one(master);
        choose(&mut s, shape, "Task");
        let as_task = picture(&s);
        set_data(&mut s, shape, "BpmnAdHoc", json!(true));
        assert_eq!(difference(&as_task, &picture(&s)), None, "{master}: a Task draws no tilde");
        assert!(truth(&mut s, shape, "Prop.BpmnAdHoc"), "{master}: the row is set");
        choose(&mut s, shape, "CollapsedSubProcess");
        let row_with_tilde = dropped("bpmn.sub-process", &[("BpmnAdHoc", "true")]);
        assert!(same_in(&row_with_tilde, &picture(&s), at::bottom_row()), "{master}: a sub-process draws it again");
    }
}

// ---- the Shape Data rows follow the kind --------------------------------------------------------------------------------------

/// The labels the Shape Data window lists for a shape, and the items of its BoundaryType list.
fn shape_data(s: &mut Session, id: u32) -> (Vec<String>, Vec<String>) {
    let listed = run(s, "shapedata.list", json!({ "id": id }));
    let fields = listed["fields"].as_array().expect("fields");
    let labels = fields.iter().map(|f| f["label"].as_str().unwrap_or_default().to_owned()).collect();
    let boundary = fields.iter().find(|f| f["row"] == "BpmnBoundaryType").expect("the BoundaryType field");
    let items = boundary["items"].as_array().expect("a list").iter().map(|i| i.as_str().unwrap_or_default().to_owned()).collect();
    (labels, items)
}

/// What the Shape Data window shows a sub-process and a task.
fn rows_of_a_sub_process() -> (Vec<String>, Vec<String>) {
    let labels = ["Categories", "Documentation", "LoopType", "SubProcessType", "IsForCompensation", "AdHoc", "BoundaryType"];
    (labels.map(str::to_owned).to_vec(), ["Default", "Call", "Event", "Transaction"].map(str::to_owned).to_vec())
}

fn rows_of_a_task() -> (Vec<String>, Vec<String>) {
    let labels = ["Categories", "Documentation", "LoopType", "TaskType", "IsForCompensation", "BoundaryType"];
    (labels.map(str::to_owned).to_vec(), ["Default", "Call"].map(str::to_owned).to_vec())
}

#[test]
fn a_converted_task_lists_the_shape_data_of_a_sub_process_and_back_as_a_task_its_own() {
    let (mut s, shape) = converted_task();
    assert_eq!(shape_data(&mut s, shape), rows_of_a_sub_process());
    choose(&mut s, shape, "Task");
    assert_eq!(shape_data(&mut s, shape), rows_of_a_task());
    set_data(&mut s, shape, "BpmnActivityType", json!("Sub-Process"));
    assert_eq!(shape_data(&mut s, shape), rows_of_a_sub_process(), "the row decides, however it is set");
}

/// The three activities follow the row the same way, as dropped and converted.
#[test]
fn the_shape_data_of_every_activity_follows_its_activity_type() {
    let dropped_as =
        [("bpmn.task", rows_of_a_task()), ("bpmn.sub-process", rows_of_a_sub_process()), ("bpmn.call-activity", rows_of_a_sub_process())];
    for (master, want) in dropped_as {
        let (mut s, shape) = one(master);
        assert_eq!(shape_data(&mut s, shape), want, "{master}: as dropped");
        for (row, after) in [("CollapsedSubProcess", rows_of_a_sub_process()), ("Task", rows_of_a_task())] {
            choose(&mut s, shape, row);
            assert_eq!(shape_data(&mut s, shape), after, "{master}: after {row}");
        }
    }
}

// ----: a sub-process or a call activity made a task ---------------------------------------------------------------------------------

/// And, for the Call Activity: no plus, a Task's items, and the border it had.
#[test]
fn a_sub_process_or_a_call_activity_set_to_task_draws_offers_and_holds_what_a_task_does() {
    for (master, boundary) in [("bpmn.sub-process", "Default"), ("bpmn.call-activity", "Call")] {
        let (mut s, shape) = one(master);
        choose(&mut s, shape, "Task");
        assert_eq!(difference(&dropped("bpmn.task", &[("BpmnBoundaryType", boundary)]), &picture(&s)), None, "{master}: it draws as a Task");
        assert_eq!(word(&mut s, shape, "BpmnBoundaryType"), boundary, "{master}: the border is kept");
        assert_eq!(menu(&s, shape), listed(TASK), "{master}");
        assert!(item(&s, shape, "BoundaryCall").begins_group, "{master}: Call is an item of its own, in a group of its own");
        assert!(!truth(&mut s, shape, "Prop.BpmnIsCollapsed"), "{master}");
    }
    let (mut call, shape) = one("bpmn.call-activity");
    let thick = thickness_at(&picture(&call), (0.0, 0.375));
    choose(&mut call, shape, "Task");
    assert_eq!(thickness_at(&picture(&call), (0.0, 0.375)), thick, "the thick border stays");
    assert!(thick > thickness_at(&dropped("bpmn.task", &[]), (0.0, 0.375)), "and it is the thick one");
}

#[test]
fn a_sub_process_set_to_task_takes_a_task_type_and_draws_its_marker() {
    let (mut s, shape) = one("bpmn.sub-process");
    choose(&mut s, shape, "Task");
    let bare = picture(&s);
    choose(&mut s, shape, "Service");
    let gear = difference(&bare, &picture(&s)).expect("the gear shows");
    assert!(within(gear, at::task_type(), 0.02), "at the upper left: {gear:?}");
    assert_eq!(difference(&dropped("bpmn.task", &[("BpmnTaskType", "Service")]), &picture(&s)), None, "as on a Task");
}

#[test]
fn a_sub_process_draws_no_task_type_marker_while_it_is_a_sub_process() {
    for master in ["bpmn.sub-process", "bpmn.call-activity"] {
        let (mut s, shape) = one(master);
        let before = picture(&s);
        set_data(&mut s, shape, "BpmnTaskType", json!("Service"));
        assert_eq!(difference(&before, &picture(&s)), None, "{master}");
    }
}

// ---- the menu follows the row ------------------------------------------------------------------------------------------------------------

/// The ticks and the items follow `BpmnActivityType` however it is set, by a menu item or in the Shape Data.
#[test]
fn the_menu_of_an_activity_follows_its_activity_type_row() {
    let (mut s, shape) = one("bpmn.task");
    let ticks = |s: &Session| (item(s, shape, "Task").checked, item(s, shape, "CollapsedSubProcess").checked);
    assert_eq!(ticks(&s), (true, false));
    choose(&mut s, shape, "CollapsedSubProcess");
    assert_eq!(ticks(&s), (false, true));
    set_data(&mut s, shape, "BpmnActivityType", json!("Task"));
    assert_eq!(ticks(&s), (true, false));
    assert_eq!(menu(&s, shape), listed(TASK));
    set_data(&mut s, shape, "BpmnActivityType", json!("Sub-Process"));
    assert_eq!(ticks(&s), (false, true));
    assert_eq!(menu(&s, shape), listed(SUB_PROCESS));
}

#[test]
fn choosing_the_kind_an_activity_already_is_changes_nothing() {
    for (master, row) in [("bpmn.task", "Task"), ("bpmn.sub-process", "CollapsedSubProcess"), ("bpmn.call-activity", "CollapsedSubProcess")] {
        let (mut s, shape) = one(master);
        assert_eq!(choose(&mut s, shape, row)["changed"], false, "{master}");
    }
}

/// The menu's `Invisible`, `FlyoutChild` and `BeginGroup` are formulas of the row, so a saved file keeps them and the menu still converts after it is opened again.
#[test]
fn a_converted_task_keeps_its_menu_through_a_save_and_can_be_converted_back() {
    let dir = crate::stencil::flowchart_tests::Dir::new();
    for name in ["converted.diacraft", "converted.vsdx", "converted.odg"] {
        let (mut s, _) = converted_task();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::new();
        run(&mut again, "file.open", json!({ "path": path }));
        let shape = again.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
        assert_eq!(menu(&again, shape), listed(SUB_PROCESS), "{name}");
        assert_eq!(shape_data(&mut again, shape), rows_of_a_sub_process(), "{name}: the Shape Data rows");
        choose(&mut again, shape, "Task");
        assert_eq!(shape_data(&mut again, shape), rows_of_a_task(), "{name}: and after the conversion");
        assert_eq!(menu(&again, shape), listed(TASK), "{name}");
        assert!(item(&again, shape, "BoundaryCall").begins_group, "{name}");
        assert!(!truth(&mut again, shape, "Prop.BpmnIsCollapsed"), "{name}");
    }
}
