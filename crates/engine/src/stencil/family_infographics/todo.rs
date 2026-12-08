//! **The to-do lists** (S-R4, S-R7): tasks of a check box and a text, and task lists that arrive holding seven.
//!
//! * S-R4, M4, M18: a task is a group of a check box (a square, or a circle where `User.BulletType` is 1), a tick and the task's words.
//!   Its words are DiaCraft's short hint ([`HINT`]); typing goes to them.
//! * S-R7; the strike-through is our reading: Mark Done sets `User.Checked` and Mark Pending clears it, in one undo step each; a done task
//!   shows the tick and strikes its words through. Each item shows only while it can act: Mark Done on a pending task, Mark Pending on a done one.
//! * S-R7, M12: a task list is a list structure (`User.msvStructureType` `List`, DiaCraft's lists of `draw/container`) with its heading;
//!   a drop of one drops seven tasks under the heading, three done and four pending (the masters the reference adds), in its bullet style, each a member of
//!   the list in order, all in the drop's one undo step; a program's drop fills it too. The list takes more through the add-to-container call
//!   (`container.add_member` with the list), at its end.
//! * M11; our reading: Change Bullet Style turns the list and every task it holds from square boxes to round ones and back, in one step.
//! * H087: top H1 → box + members: the list's handle at its right edge sets its width; its heading
//!   follows.

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value as Json, json};

use super::kit::{self, GROUP, Look};
use crate::draw::actions::{Behaviour, Handler, Literal, Local};
use crate::draw::sheet::{Write, apply};
use crate::draw::ties::{LIST_MEMBERS, Ties};
use crate::draw::{Follow, Problem, drop_shape_from, shape_frame};
use crate::sheetview::Target;
use crate::stencil::family_general::figure::{Facts, Pen, f, h};
use crate::stencil::meta::ActionRow;
use crate::stencil::{builtin_stencil, number_text};

/// The words of a task on drop.
pub(super) const HINT: &str = "Task";

/// A task's two items.
pub(crate) static TASK_ACTIONS: [ActionRow; 2] = [
    ActionRow::new("MarkDone", "Mark Done")
        .hidden_when("User.Checked")
        .does(Behaviour::Choose { cell: Local::User("Checked"), value: Literal::Bool(true) }),
    ActionRow::new("MarkPending", "Mark Pending")
        .hidden_when("NOT(User.Checked)")
        .does(Behaviour::Choose { cell: Local::User("Checked"), value: Literal::Bool(false) }),
];

/// A list's item.
pub(crate) static LIST_ACTIONS: [ActionRow; 1] = [ActionRow::new("ChangeBulletStyle", "Change Bullet Style").does(Behaviour::Run(CHANGE_BULLETS))];

/// Change Bullet Style.
pub(crate) const CHANGE_BULLETS: Handler = Handler { word: "change_bullet_style", run: change_bullets };

/// The lists a drop fills: the list master, the master of its pending tasks and of its done ones (M12).
const LISTS: [(&str, &str, &str); 4] = [
    ("todo-list.task-list", "todo-list.task", "todo-list.task-2-marked"),
    ("todo-list.task-list-2", "todo-list.task", "todo-list.task-2-marked"),
    ("todo-list.task-list-3", "todo-list.task-2", "todo-list.task-2-marked"),
    ("todo-list.task-list-4", "todo-list.task", "todo-list.task-2-marked"),
];

/// How many done and pending tasks a drop of a list makes (M12: "3 Task 2 Marked, 4 Task").
const DONE: usize = 3;
const PENDING: usize = 4;

/// The heading of a list on paper, and the room round its tasks (M4, M12: `User.msvSDContainerMargin` 0.02 in), in inches.
const HEADING: f64 = 0.2;
const MARGIN: f64 = 0.02;

/// Whether a drop of the built-in master `id` makes more shapes than its own (a test that counts the shapes of one drop passes them over).
pub(crate) fn fills_on_drop(id: &str) -> bool {
    LISTS.iter().any(|(list, ..)| *list == id)
}

/// Draws a task or a list.
pub(super) fn draw(facts: &'static Facts, pen: &mut Pen, look: &mut Look) {
    if facts.id.contains("task-list") {
        return list(facts, pen, look);
    }
    look.no_words_member = true;
    look.locked = false;
    let square = crate::stencil::family_business_visual::kit::rect(0.0, 0.0, 1.0, 1.0).open().hidden_when(format!("{GROUP}!User.BulletType=1"));
    let circle = crate::stencil::family_business_visual::kit::oval(0.0, 0.0, 1.0, 1.0).open().hidden_when(format!("{GROUP}!User.BulletType<>1"));
    let box_member = kit::part("Check box", (0.022, 0.2, 0.111, 0.8), vec![square, circle])
        .cell("LineColor", Cell::with_formula(&kit::highlight(), None))
        .cell("LineWeight", kit::points(0.75));
    pen.member(box_member);
    let tick = crate::stencil::family_business_visual::kit::polyline(&[(0.1, 0.55), (0.4, 0.2), (0.95, 0.95)])
        .hidden_when(format!("NOT({GROUP}!User.Checked)"));
    let tick_member = kit::part("Tick", (0.022, 0.2, 0.111, 0.8), vec![tick])
        .cell("LineColor", Cell::with_formula(&kit::highlight(), None))
        .cell("LineWeight", kit::points(1.5));
    pen.member(tick_member);
    // The words: struck through and grey when the task is done.
    let words = kit::words(kit::part("Text", (0.15, 0.0, 1.0, 1.0), vec![kit::unpainted()]), HINT, look.text_pt);
    for (addr, cell) in words_cells() {
        look.member_cells.push((pen.members.len(), addr, cell));
    }
    pen.member(words);
}

/// The cells of a task's words member the finisher writes: the strike-through and the colour that follow `User.Checked`, and the left alignment.
fn words_cells() -> [(CellAddr, Cell); 3] {
    [
        (CellAddr::in_row("Character", None, RowKey::Ix(0), "Strikethru"), Cell::with_formula(&format!("{GROUP}!User.Checked"), None)),
        (
            CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"),
            Cell::with_formula(&format!("IF({GROUP}!User.Checked,RGB(128,128,128),THEMEVAL(\"TextColor\",RGB(0,0,0)))"), None),
        ),
        (CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), kit::number(0.0)),
    ]
}

/// A list: its heading at the top, in a tinted band for Task List 4, and ruled lines under its places for Task List 3.
fn list(facts: &'static Facts, pen: &mut Pen, look: &mut Look) {
    let heading = match facts.id {
        "todo-list.task-list-2" => "Week 1",
        "todo-list.task-list-3" => "Month",
        "todo-list.task-list-4" => "Year 2022",
        _ => "Day",
    };
    let (_, tall) = facts.metric_inches();
    let band = kit::tidy(1.0 - HEADING / tall);
    if facts.id == "todo-list.task-list-3" {
        let lines: Vec<_> = (1..=7)
            .map(|k| {
                #[allow(clippy::cast_precision_loss, reason = "seven places")]
                let y = kit::tidy(band - f64::from(k) * (band - MARGIN / tall) / 7.0);
                crate::stencil::family_business_visual::kit::polyline(&[(0.0, y), (1.0, y)])
            })
            .collect();
        pen.member(kit::part("Rules", (0.0, 0.0, 1.0, 1.0), lines).cell("LineColor", Cell::with_formula(&kit::light(), None)));
    }
    let fill = if facts.id == "todo-list.task-list-4" { vec![kit::rect(0.0, 0.0, 1.0, 1.0)] } else { vec![kit::unpainted()] };
    let member = kit::part("Heading", (0.0, band, 1.0, 1.0), fill);
    let member = if facts.id == "todo-list.task-list-4" { kit::filled(member, &kit::light()) } else { member };
    look.words = None;
    pen.member(kit::words(member, heading, look.text_pt));
    look.no_words_member = true;
    look.locked = false;
    // The resize handle at the middle of the right edge.
    pen.handle_at(0, f("Width"), h(0.5));
}

/// A number a cell of the shape `id` works out to.
fn number(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?.value.cell?.value.as_ref()?.number()
}

/// The drag law of a list's handle: the list's width where the handle is let go, at least a fifth of an inch.
pub(super) fn drag_writes(facts: &Facts, doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<Json> {
    if !facts.id.contains("task-list") || !matches!(row, "Resize" | "0" | "Row_1") {
        return None;
    }
    let width = number(doc, page, id, &CellAddr::direct("Width"))?;
    let new = (width + delta.0).max(0.2);
    Some(json!({"writes": [{"page": page, "id": id, "cell": "Width", "formula": format!("{} in", number_text(new))}]}))
}

/// A write of `User.BulletType` of the shape `id`.
fn bullet_write(page: u32, id: u32, kind: f64) -> Write {
    Write {
        target: Target::Shape { id, page: Some(page), master: None },
        addr: CellAddr::in_row("User", None, RowKey::name("BulletType"), "Value"),
        text: number_text(kind),
        force: false,
    }
}

/// The members of the list `id`, in its order.
fn members(doc: &Document, page: u32, id: u32) -> Vec<u32> {
    let Some(at) = doc.find_shape(Owner::Page(page), id) else { return Vec::new() };
    doc.shape(&at).and_then(|s| Ties::of_shape(s)).map(|t| t.ids(LIST_MEMBERS)).unwrap_or_default().into_iter().filter(|m| *m != id).collect()
}

/// Whether the shape `id` has a `User.BulletType` row a write may change.
fn has_bullets(doc: &Document, page: u32, id: u32) -> bool {
    number(doc, page, id, &CellAddr::in_row("User", None, RowKey::name("BulletType"), "Value")).is_some()
}

/// Change Bullet Style: the list's `User.BulletType` and every task's it holds, turned between square (0) and round (1), in one step.
fn change_bullets(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let now = number(doc, page, id, &CellAddr::in_row("User", None, RowKey::name("BulletType"), "Value"))
        .ok_or_else(|| Problem::bad(format!("shape {id} is not a task list: it has no bullet style")))?;
    let next = if now == 1.0 { 0.0 } else { 1.0 };
    let mut writes = vec![bullet_write(page, id, next)];
    writes.extend(members(doc, page, id).into_iter().filter(|m| has_bullets(doc, page, *m)).map(|m| bullet_write(page, m, next)));
    apply(doc, &writes, true).map(|_| ())
}

/// After the drop of the master `master` as the shape `id` of `page`: the tasks of a list a drop fills, in words for the drop's answer; `None`
/// for any other master. `above` is the greatest `ID` of the page, which the new tasks' are above.
pub(crate) fn on_drop(doc: &mut Document, page: u32, id: u32, master: &str, above: u32) -> Result<Option<String>, Problem> {
    let Some((_, pending, done)) = LISTS.iter().find(|(list, ..)| *list == master) else { return Ok(None) };
    let masters = builtin_stencil("todo-list").map(|s| s.masters()).unwrap_or_default();
    let spec_of = |want: &str| masters.iter().find(|m| m.id == want).ok_or_else(|| Problem::failed(format!("no master {want}")));
    let (pending, done) = (spec_of(pending)?, spec_of(done)?);
    let own = masters.iter().find(|m| m.id == master).map_or(1.0, |m| m.height);
    let frame = shape_frame(doc, page, id).ok_or_else(|| Problem::failed(format!("page {page} has no shape {id}")))?;
    let scale = if own > 0.0 { frame.height / own } else { 1.0 };
    let (left, top) = (frame.pin_x - frame.width / 2.0, frame.pin_y + frame.height / 2.0);
    let bullets = number(doc, page, id, &CellAddr::in_row("User", None, RowKey::name("BulletType"), "Value")).unwrap_or(0.0);
    let mut made = Vec::with_capacity(DONE + PENDING);
    let mut next = above.max(id);
    let mut offset = (HEADING) * scale;
    for k in 0..DONE + PENDING {
        let spec = if k < DONE { done } else { pending };
        let info = drop_shape_from(doc, page, spec, (left, top), next, Follow::Page, Some("todo-list"))?;
        next = next.max(info.id);
        let (x, y) = (left + MARGIN * scale + info.width / 2.0, top - offset - info.height / 2.0);
        crate::draw::move_shapes(doc, page, &[info.id], x - left, y - top)?;
        offset += info.height;
        made.push(info.id);
    }
    crate::draw::container::fill_list(doc, page, id, &made)?;
    let writes: Vec<Write> = made.iter().map(|m| bullet_write(page, *m, bullets)).collect();
    apply(doc, &writes, true)?;
    Ok(Some(format!("filled the task list with {} tasks", DONE + PENDING)))
}
