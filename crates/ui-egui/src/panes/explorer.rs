//! Drawing Explorer: a tree of the document: the foreground pages and the background pages, each with
//! its Shapes and Layers folders, the styles, the masters and the patterns. A row for a page goes to that page (`page.select`), a row for a shape selects it
//! (`window.explorerPick`), F2 renames (`window.explorerRename`), and folders open and close (`window.explorerBranch`).
//!
//! **The work is bounded** (counted by tests, `work.rs`): the tree is worked out from the document once for each revision of the drawing, a folder's names are
//! read when it is open, and only the rows in view are drawn.
//!
//! **A right click on the drawing (the first row), a page, a shape, a style or a master opens its ShapeSheet** (the Drawing Explorer row): the
//! document's, the page's, the shape's, the style's, and the master's first top-level shape (DiaCraft has no master window, so the explorer
//! opens the shape of the master, where its cells are).
//!
//! Choices no specification settles (ours): a master whose pattern flags name a fill pattern, a line pattern or a line end is listed under that name and not under
//! Masters; a page the sheet's `UIVisibility` hides from lists is listed all the same, as the page tabs list it.

mod commands;
mod rename;
mod rows;
mod tree;

use std::collections::{HashMap, HashSet};

use egui::{Align2, Key, Modifiers, Sense, Ui, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::edit::keyboard_menu::{MenuAgain, opened_again};
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, paint_button_bg};

use diacraft_engine::EngineError;
use diacraft_engine::doc::{CellAddr, Document, Resolver, ShapeType, SheetRef};
use rename::Naming;
use rows::{Glyph, Look, ROW_H, element_of};
use tree::{Line, Node, Tree};

/// A branch of the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Branch {
    ForegroundPages,
    BackgroundPages,
    Masters,
    Styles,
    FillPatterns,
    LinePatterns,
    LineEnds,
}

impl Branch {
    /// The branches in the order R20 lists them: foreground pages, background pages, styles, masters, fill patterns, line patterns and line ends.
    pub const ALL: [Branch; 7] = [
        Branch::ForegroundPages,
        Branch::BackgroundPages,
        Branch::Styles,
        Branch::Masters,
        Branch::FillPatterns,
        Branch::LinePatterns,
        Branch::LineEnds,
    ];

    /// The word the window command and `ui.elements` call it.
    pub const fn word(self) -> &'static str {
        match self {
            Branch::ForegroundPages => "foreground_pages",
            Branch::BackgroundPages => "background_pages",
            Branch::Masters => "masters",
            Branch::Styles => "styles",
            Branch::FillPatterns => "fill_patterns",
            Branch::LinePatterns => "line_patterns",
            Branch::LineEnds => "line_ends",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Branch::ForegroundPages => "Foreground Pages",
            Branch::BackgroundPages => "Background Pages",
            Branch::Masters => "Masters",
            Branch::Styles => "Styles",
            Branch::FillPatterns => "Fill Patterns",
            Branch::LinePatterns => "Line Patterns",
            Branch::LineEnds => "Line Ends",
        }
    }

    pub fn from_name(name: &str) -> Option<Branch> {
        let name = name.trim();
        Branch::ALL.into_iter().find(|b| b.word().eq_ignore_ascii_case(name) || b.title().eq_ignore_ascii_case(name))
    }

    /// Whether the branch is unfolded before the person has chosen: the pages are, the rest is not.
    const fn unfolded_at_first(self) -> bool {
        matches!(self, Branch::ForegroundPages | Branch::BackgroundPages)
    }

    /// The branch a master with these pattern flags is listed under.
    fn of_master(flags: Option<u32>) -> Branch {
        match flags {
            Some(1 | 65) => Branch::LinePatterns,
            Some(2 | 1026) => Branch::LineEnds,
            Some(4100 | 20484) => Branch::FillPatterns,
            _ => Branch::Masters,
        }
    }
}

impl Branch {
    /// Where the branch is in [`Branch::ALL`].
    fn at(self) -> usize {
        Branch::ALL.iter().position(|b| *b == self).unwrap_or(0)
    }
}

/// What the tree remembers: the branches and folders the person has folded or opened, the tree as it was made for the last revision, the row last picked and the
/// name being typed.
#[derive(Default)]
pub struct ExplorerState {
    chosen: HashMap<Branch, bool>,
    open: HashSet<Node>,
    /// Counts the folds and unfolds, so that the rows are laid out again after one.
    version: u64,
    tree: Option<Tree>,
    menu: Option<MenuAgain>,
    cursor: Option<Node>,
    naming: Option<Naming>,
    /// The last pass in which a row of the tree or its name box held the keyboard.
    keys_pass: Option<u64>,
}

impl ExplorerState {
    /// A drawing replaced the open one: the tree of the old one is not shown for the new. The branches the person folded or unfolded stay as they are.
    pub(crate) fn forget_tree(&mut self) {
        self.tree = None;
        self.open.clear();
        self.version += 1;
        self.cursor = None;
        self.naming = None;
    }

    pub fn is_open(&self, branch: Branch) -> bool {
        self.chosen.get(&branch).copied().unwrap_or(branch.unfolded_at_first())
    }

    fn is_open_node(&self, node: Node) -> bool {
        match node {
            Node::Branch(branch) => self.is_open(branch),
            node => self.open.contains(&node),
        }
    }

    fn set_open(&mut self, node: Node, open: bool) {
        match node {
            Node::Branch(branch) => {
                self.chosen.insert(branch, open);
            }
            node if open => {
                self.open.insert(node);
            }
            node => {
                self.open.remove(&node);
            }
        }
        self.version += 1;
    }
}

/// The object whose ShapeSheet a row's menu opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SheetOf {
    Document,
    Page(u32),
    Shape { page: u32, id: u32 },
    Style(u32),
    Master(u32),
}

impl SheetOf {
    fn of(node: Node) -> Option<SheetOf> {
        match node {
            Node::Page(id) => Some(SheetOf::Page(id)),
            Node::Shape { page, id } => Some(SheetOf::Shape { page, id }),
            Node::Style(id) => Some(SheetOf::Style(id)),
            Node::Master(id) => Some(SheetOf::Master(id)),
            _ => None,
        }
    }
}

/// What a press on a row asks for; done when every row is drawn, so that the tree does not change under them.
enum Act {
    Toggle(Node),
    Pick(Node),
}

impl DiacraftApp {
    /// Whether a branch of Drawing Explorer is unfolded. For tests and the window state.
    pub fn explorer_branch_open(&self, branch: Branch) -> bool {
        self.ui.panes.explorer.is_open(branch)
    }

    /// The window state's word for the branches that are unfolded.
    pub(crate) fn explorer_state(&self) -> Value {
        json!(Branch::ALL.iter().filter(|b| self.ui.panes.explorer.is_open(**b)).map(|b| b.word()).collect::<Vec<_>>())
    }

    /// Whether a row of the tree or its name box holds the keyboard, so that the drawing's keys stand aside.
    pub(crate) fn explorer_keys_held(&self, ctx: &egui::Context) -> bool {
        self.ui.panes.explorer.keys_pass.is_some_and(|pass| ctx.cumulative_pass_nr().saturating_sub(pass) <= 1)
    }

    fn explorer_hold_keys(&mut self, ctx: &egui::Context) {
        self.ui.panes.explorer.keys_pass = Some(ctx.cumulative_pass_nr());
    }

    pub(super) fn explorer_body(&mut self, ui: &mut Ui, t: &Tokens) {
        let key = (self.ui.generation, self.session.revision());
        // The tree is made again only when the drawing is another revision of another generation.
        let counted = self.ui.panes.explorer.tree.take().filter(|tree| tree.key == key);
        let mut tree = match counted {
            Some(tree) => tree,
            None => match self.session.document() {
                Some(doc) => Tree::counted(doc, key),
                None => {
                    ui.add(egui::Label::new(egui::RichText::new("No drawing open.").font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
                    return;
                }
            },
        };
        if let Some(doc) = self.session.document() {
            let state = &self.ui.panes.explorer;
            tree.lay_out(doc, state.version, &|node| state.is_open_node(node));
        }
        // A name box whose row is not listed any more is dropped.
        let gone = self.ui.panes.explorer.naming.as_ref().is_some_and(|n| !tree.lines.iter().any(|l| l.node == n.node));
        if gone {
            self.ui.panes.explorer.naming = None;
        }
        let mut focused = self.drawing_row(ui, t);
        let (acts, rows_focused) = self.tree_rows(ui, t, &mut tree);
        focused |= rows_focused;
        for act in acts {
            self.explorer_act(act);
        }
        if focused {
            self.explorer_hold_keys(ui.ctx());
            if self.ui.panes.explorer.naming.is_none() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F2)) {
                self.explorer_f2();
            }
        }
        self.ui.panes.explorer.tree = Some(tree);
    }

    /// Draws the rows in view, and takes the room the others would have. → what was pressed, and whether one of the rows holds the keyboard.
    fn tree_rows(&mut self, ui: &mut Ui, t: &Tokens, tree: &mut Tree) -> (Vec<Act>, bool) {
        let gap = ui.spacing().item_spacing.y;
        let stride = ROW_H + gap;
        let total = tree.lines.len();
        let (top, clip) = (ui.cursor().top(), ui.clip_rect());
        let row_at = |y: f32| (((y - top) / stride).max(0.0) as usize).min(total);
        let (first, last) = (row_at(clip.top()), row_at(clip.bottom()).saturating_add(1).min(total));
        let space = |ui: &mut Ui, rows: usize| {
            if rows > 0 {
                let height = rows as f32 * stride - gap;
                ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
            }
        };
        let marked = self.explorer_marks();
        let current = self.current_page();
        let mut acts = Vec::new();
        let mut focused = false;
        space(ui, first);
        for line in tree.lines.get(first..last).unwrap_or_default().to_vec() {
            let words = self.session.document().map_or_else(String::new, |doc| tree.caption(doc, &line));
            let glyph = self.session.document().map_or(Glyph::None, |doc| glyph_of(doc, tree, &line));
            let selected = match line.node {
                Node::Page(page) => Some(page) == current,
                Node::Shape { page, id } => Some(page) == current && marked.contains(&id),
                _ => false,
            };
            let row = rows::draw(ui, t, &line, &Look { words: &words, glyph, marked: selected });
            focused |= row.row.has_focus() || row.arrow.as_ref().is_some_and(egui::Response::has_focus);
            let name = element_of(line.node);
            self.note(name.clone(), row.row.rect, true);
            if let Some(arrow) = &row.arrow {
                self.note(format!("explorer.toggle.{}", name.trim_start_matches("explorer.")), arrow.rect, true);
            }
            self.row_pressed(&line, &row, &mut acts);
            if let Some(of) = SheetOf::of(line.node) {
                self.sheet_row_menu(&row.row, of);
            }
            self.explorer_name_box(ui, t, tree, &line, row.words);
        }
        space(ui, total.saturating_sub(last));
        (acts, focused)
    }

    /// What a press on a row or on its arrow asks for.
    fn row_pressed(&mut self, line: &Line, row: &rows::Row, acts: &mut Vec<Act>) {
        if row.arrow.as_ref().is_some_and(egui::Response::clicked) {
            acts.push(Act::Toggle(line.node));
        }
        let folder_row = matches!(line.node, Node::Branch(_) | Node::Shapes(_) | Node::Layers(_) | Node::Members { .. });
        if row.row.clicked() {
            row.row.request_focus();
            self.ui.panes.explorer.cursor = Some(line.node);
            if !folder_row {
                acts.push(Act::Pick(line.node));
            } else if line.folder && !row.row.double_clicked() {
                // A folder's row opens and closes it; the second click of a double click does not close it again.
                acts.push(Act::Toggle(line.node));
            }
        }
        if !folder_row && line.folder && row.row.double_clicked() {
            acts.push(Act::Toggle(line.node));
        }
    }

    /// The shapes selected on the page on view, whose rows are marked.
    fn explorer_marks(&mut self) -> HashSet<u32> {
        let current = self.current_page();
        if self.ui.edit.selection_page() != current {
            return HashSet::new();
        }
        self.ui.edit.selection().iter().chain(self.selected_guide_ids()).copied().collect()
    }

    fn explorer_act(&mut self, act: Act) {
        let done = match act {
            Act::Toggle(node) => {
                let open = !self.ui.panes.explorer.is_open_node(node);
                self.ui.panes.explorer.set_open(node, open);
                return;
            }
            Act::Pick(Node::Page(id)) => self.execute("page.select", &json!({ "id": id })),
            Act::Pick(Node::Shape { page, id }) => self.execute("window.explorerPick", &json!({ "id": id, "page": page })),
            Act::Pick(_) => return,
        };
        if let Err(e) = done {
            self.set_notice(&refusal_words(&e));
        }
    }

    /// F2 on the row last picked: its name box, or why it has none.
    fn explorer_f2(&mut self) {
        let params = match self.ui.panes.explorer.cursor {
            None => return,
            Some(Node::Branch(_) | Node::Shapes(_) | Node::Layers(_) | Node::Members { .. }) => {
                self.set_notice("Folders keep their names.");
                return;
            }
            Some(Node::Page(id)) => json!({ "of": "page", "id": id }),
            Some(Node::Shape { page, id }) => json!({ "of": "shape", "page": page, "id": id }),
            Some(Node::Layer { page, ix }) => json!({ "of": "layer", "page": page, "id": ix }),
            Some(Node::Style(id)) => json!({ "of": "style", "id": id }),
            Some(Node::Master(id)) => json!({ "of": "master", "id": id }),
        };
        if let Err(e) = self.execute("window.explorerRename", &params) {
            self.set_notice(&refusal_words(&e));
        }
    }

    /// The first row, the drawing: a right click opens its ShapeSheet. → whether it holds the keyboard.
    fn drawing_row(&mut self, ui: &mut Ui, t: &Tokens) -> bool {
        let name = self.display_name();
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ListItem, true, &name));
        paint_button_bg(ui, r, &resp, true, false, t, 3);
        let clip = ui.painter().with_clip_rect(r);
        clip.text(pos2(r.left() + 8.0, r.center().y), Align2::LEFT_CENTER, &name, theme::font_strong(size::LABEL), t.text);
        self.note("explorer.drawing", r, true);
        self.sheet_row_menu(&resp, SheetOf::Document);
        if resp.clicked() {
            resp.request_focus();
            self.ui.panes.explorer.cursor = None;
        }
        resp.has_focus()
    }

    /// The right-click menu of a row that has a sheet: Show ShapeSheet.
    fn sheet_row_menu(&mut self, resp: &egui::Response, of: SheetOf) {
        let t = Tokens::get(&resp.ctx);
        let mut chosen = false;
        let popup = egui::Popup::context_menu(resp);
        let popup = opened_again(popup, resp, &mut self.ui.panes.explorer.menu);
        popup.show(|ui| {
            ui.set_width(170.0);
            let (rect, row) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
            widgets::name_button(&row, true, "Show ShapeSheet");
            paint_button_bg(ui, rect, &row, true, false, &t, 3);
            ui.painter().text(pos2(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, "Show ShapeSheet", theme::font(size::LABEL), t.text);
            self.note("explorer.menu.sheet", rect, true);
            if row.clicked() {
                chosen = true;
                ui.close();
            }
        });
        if !chosen {
            return;
        }
        let params = match of {
            SheetOf::Document => json!({"of": "document"}),
            SheetOf::Page(id) => json!({"of": "page", "page": id}),
            SheetOf::Shape { page, id } => json!({"of": "shape", "page": page, "id": id}),
            SheetOf::Style(id) => json!({"of": "style", "style": id}),
            SheetOf::Master(id) => {
                // The master's first top-level shape that is not deleted, where its cells are; a master with none has its page sheet.
                let shape = self.session().document().and_then(|d| d.master(id)).and_then(|m| m.shapes.iter().find(|s| !s.del).map(|s| s.id));
                match shape {
                    Some(shape) => json!({"of": "master", "master": id, "id": shape}),
                    None => json!({"of": "master", "master": id}),
                }
            }
        };
        if let Err(e) = self.execute("window.shapesheet", &params) {
            self.set_notice(&e.to_string());
        }
    }
}

/// The icon of a row.
fn glyph_of(doc: &Document, tree: &Tree, line: &Line) -> Glyph {
    match line.node {
        Node::Page(_) => Glyph::Page,
        Node::Branch(_) | Node::Shapes(_) | Node::Layers(_) | Node::Members { .. } => Glyph::Folder,
        Node::Layer { .. } => Glyph::Layer,
        Node::Style(_) => Glyph::Style,
        Node::Master(_) => Glyph::Master,
        Node::Shape { .. } => {
            let Some((shape, at)) = tree.shape_of(doc, line).zip(tree.shape_ref(line)) else { return Glyph::Shape };
            match shape.kind {
                ShapeType::Guide => Glyph::Guide,
                _ if is_one_d(doc, &SheetRef::Shape(at)) => Glyph::Connector,
                ShapeType::Group => Glyph::Group,
                _ => Glyph::Shape,
            }
        }
    }
}

/// Whether a shape has two ends: a connector or a line.
fn is_one_d(doc: &Document, sheet: &SheetRef) -> bool {
    let res = Resolver::new(doc);
    ["BeginX", "EndX"]
        .iter()
        .all(|name| res.resolve(sheet, &CellAddr::direct(name)).is_some_and(|f| f.formula.cell.is_some() || f.value.cell.is_some()))
}

/// The words of a refused command for the status bar: its own, without the name of the command.
fn refusal_words(e: &EngineError) -> String {
    match e {
        EngineError::BadParams { msg, .. } => msg.clone(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_master_is_listed_under_what_its_pattern_flags_say() {
        assert_eq!(Branch::of_master(None), Branch::Masters);
        assert_eq!(Branch::of_master(Some(0)), Branch::Masters);
        assert_eq!(Branch::of_master(Some(1)), Branch::LinePatterns);
        assert_eq!(Branch::of_master(Some(65)), Branch::LinePatterns);
        assert_eq!(Branch::of_master(Some(2)), Branch::LineEnds);
        assert_eq!(Branch::of_master(Some(1026)), Branch::LineEnds);
        assert_eq!(Branch::of_master(Some(4100)), Branch::FillPatterns);
        assert_eq!(Branch::of_master(Some(20484)), Branch::FillPatterns);
    }

    #[test]
    fn branches_are_found_by_word_or_title_and_the_pages_start_unfolded() {
        assert_eq!(Branch::from_name("masters"), Some(Branch::Masters));
        assert_eq!(Branch::from_name(" Line Ends "), Some(Branch::LineEnds));
        assert_eq!(Branch::from_name("nothing"), None);
        let state = ExplorerState::default();
        assert!(state.is_open(Branch::ForegroundPages) && !state.is_open(Branch::Styles));
        let mut words: Vec<&str> = Branch::ALL.iter().map(|b| b.word()).collect();
        words.sort_unstable();
        words.dedup();
        assert_eq!(words.len(), Branch::ALL.len());
    }
}
