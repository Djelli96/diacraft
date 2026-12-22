//! The Layer Properties, Assign to Layer and New Layer dialogs: Home > Editing > Layers (ribbon map
//! `LayersMenu`, `LayerPropertiesDialog` and `LayerDialog`).
//!
//! **Layer Properties**: a list of the page's layers with the columns **Name**, **#** (the shapes on the layer), **Visible**, **Print**, **Active**, **Lock**, **Snap**,
//! **Glue** and **Color** (the last seven check boxes), the buttons **New...**, **Remove** and **Rename...**, a **Layer color** row of swatches (the first sixteen colours of
//! the document's table, and None) with a **Transparency** slider and percent box, a box **Remove unreferenced layers**, and **Apply**, **OK** and **Cancel**.
//!
//! * **The dialog works on a draft**, as the Page Setup and Snap & Glue dialogs do: nothing is sent until Apply or OK, and then **one `command.batch`** (one undo step, "Layer
//!   Properties") runs, in this order, `layer.delete` for each layer removed, `layer.set` for each layer changed, `layer.add` for each layer made, and `layer.delete
//!   {unreferenced}` when the box is ticked. Layers are named by their names, which are unique on a page, so the removals do not move the numbers the rest are found by.
//!   Cancel and Escape send nothing. **Apply is greyed while the draft would send nothing**, and greyed again once it has applied (R34 (c)).
//! * **Remove** on a layer that has shapes asks first (R22 says the desktop deletes them; the project asks, the project rule): *Delete the layer and its shapes*
//!   or *Delete the layer, keep the shapes*. A layer with no shape goes at once. **Rename...** opens the selected row's name for typing. A name the engine refuses (empty,
//!   repeated, too long, one of the five names the OpenDocument format reserves) is said in the dialog, which stays open.
//! * **A locked layer cannot be active**: ticking Lock clears Active in the draft, and the Active box of a locked row is greyed out.
//! * **The Color box** is on when the layer has a colour: ticking it gives the layer the colour of the swatch last chosen (the table's second colour, by default), clearing
//!   it is None (255). **Transparency** is 0 to 100 percent and is kept as the cell's share (`ColorTrans`).
//!
//! **Assign to Layer**: a list **On layer(s):** of the page's layers, a box for each, ticked for a layer every shape selected is on, clear for one none is on, and
//! **mixed** (a dash) for a layer only some are on; a press on a box turns it on, or off when it was on. Buttons **All**, **None** (both greyed while the list is empty) and
//! **New...**, a box **Preserve group member layers** (ticked: a group's own layers change and its members keep theirs), **OK** and **Cancel**. OK sends one `command.batch`
//! (one undo step, "Assign to layer"): `layer.add` for each layer made, then `layer.assign` (`mode: add`) for the boxes turned on and (`mode: remove`) for those turned off,
//! so a mixed box left alone changes nothing. A locked layer's box is greyed out: a locked layer takes no new shapes. **On a page with no layer it opens with New
//! Layer over it** (R34 (a)).
//!
//! **New Layer** (R34 (b)): **New...** of either dialog opens a dialog of its own over it, with a **Layer name** box, **OK**, **Cancel** and Help. OK gives the name to the
//! dialog under it, which makes the layer with its own OK (or Apply); a name the engine refuses is said in New Layer, which stays open. Enter is its OK and Escape its
//! Cancel, and the dialog under it takes neither.
use crate::theme::{self, Tokens, size};
/// The state of the dialogs.
#[derive(Default)]
pub struct LayersState {
struct Row {
    was: Option<Layer>,
    name: String,
    visible: bool,
    print: bool,
    active: bool,
    lock: bool,
    snap: bool,
    glue: bool,
    colour: Option<(u8, u8, u8)>,
    transparency: f64,
}

impl Row {
    fn of(layer: &Layer) -> Row {
    fn made(name: &str) -> Row {
    fn shapes(&self) -> usize {
    fn set_params(&self, page: u32) -> Option<Value> {
    fn add_params(&self, page: u32) -> Value {
/// The Layer Properties dialog while it is open.
pub struct PropertiesDialog {
    page: u32,
    rows: Vec<Row>,
    selected: Option<usize>,
    renaming: Option<usize>,
    /// The New Layer dialog over this one, while it is open.
    new_layer: Option<NewLayer>,
    /// The row Remove asked about, while its question is on.
    confirm: Option<usize>,
    unreferenced: bool,
    /// The swatch last chosen, for the Color box of a row that has none.
    swatch: Option<(u8, u8, u8)>,
    error: Option<String>,
}

impl PropertiesDialog {
    fn new(page: u32, layers: &[Layer]) -> PropertiesDialog {
    /// The commands OK sends, in order (see the module documentation).
    fn commands(&self) -> Vec<(&'static str, Value)> {
    /// Takes row `at` out, with its shapes or without them.
    fn remove(&mut self, at: usize, with_shapes: bool) {
    fn add(&mut self, name: &str) {
    fn colour_for_box(&self, table: &[(u8, u8, u8)]) -> Option<(u8, u8, u8)> {
/// The Assign to Layer dialog while it is open.
pub struct AssignDialog {
    page: u32,
    ids: Vec<u32>,
    rows: Vec<AssignRow>,
    /// The New Layer dialog over this one, while it is open.
    new_layer: Option<NewLayer>,
    preserve: bool,
    error: Option<String>,
}

    fn commands(&self) -> Vec<(&'static str, Value)> {
    fn cycle(&mut self, at: usize) {
    fn add(&mut self, name: String, prompt: bool) {
    pub fn new_layer_open(&self) -> bool {

                crate::widgets::dialog_help(ui, "new_layer", None);
        crate::ask::keep_centred(ctx, modal.response.rect);
        if !typing && !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                crate::widgets::dialog_help(ui, "layer_properties", None);
        crate::ask::keep_centred(ctx, modal.response.rect);
            } else if d.renaming.is_some() {
                d.renaming = None;
            } else {
                cancel = true;
            }
        }
        if own_keys && !typing && d.confirm.is_none() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
        let (mut ok, mut cancel) = (false, false);
            ui.label(RichText::new("On layer(s):").font(theme::font(size::LABEL)).color(t.text_dim));
            let scroll = egui::ScrollArea::vertical()
                .id_salt("assign_layer_list")
                .min_scrolled_height(list_h)
                .max_height(list_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for at in 0..d.rows.len() {
                            &t,
                });
            seen.push(("assign.list".to_owned(), scroll.inner_rect, true));
                    let b =
                        ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(64.0, 24.0)));
                crate::widgets::dialog_help(ui, "assign_layer", None);
                        if key == "assign.ok" { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
            cancel = true;
        }
        if own_keys && !typing && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            ok = true;
        }
        self.ui.layers.assign = Some(d);
        if cancel {
            self.close_assign_layer();
        } else if ok {
            self.apply_assign_layer();
        }
        for at in 0..d.rows.len() {
                let edit =
                    ui.add(egui::TextEdit::singleline(&mut row.name).desired_width(140.0).char_limit(MAX_NAME_CHARS).font(theme::font(size::LABEL)));
                edit.request_focus();
                if edit.lost_focus() {
                    d.renaming = None;
                }
                    d.renaming = Some(at);
                "layers.rename" => d.renaming = d.selected,
        let slider = ui.add_enabled(enabled, egui::Slider::new(&mut percent, 0.0..=100.0).show_value(false).integer());
