//! Map a chosen employee file by column position before sending it to the engine.
use crate::{FileHost, FilePicker, Want, startup_wizard::Body};
use crate::{app::DiacraftApp, startup_wizard::Setup};
use diacraft_engine::stencil::Units;
use diacraft_engine::{
    data::{SourceKind, Table},
    org_import::{self, EmployeeSource, Mapping, Preview},
};
use egui::{ComboBox, Ui};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{
    Arc,
    mpsc::{self, Receiver, TryRecvError},
};

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Source,
    Table,
    Mapping,
    Pages,
    Decision,
}

pub(crate) struct Import {
    step: Step,
    path: String,
    format: Option<&'static str>,
    source: Option<EmployeeSource>,
    choice: usize,
    headers: bool,
    table: Option<Table>,
    mapping: Option<Mapping>,
    summary: Option<Preview>,
    empty: bool,
    allow_empty: bool,
    dismiss: bool,
    picker: Option<FilePicker>,
    host: Option<Arc<dyn FileHost>>,
    pending: Option<Receiver<Option<PathBuf>>>,
    held: Option<PathBuf>,
    picker_error: Option<String>,
}

impl Import {
    pub fn new(allow_empty: bool, picker: Option<FilePicker>, host: Option<Arc<dyn FileHost>>) -> Self {
        Self {
            step: Step::Source,
            path: String::new(),
            format: None,
            source: None,
            choice: 0,
            headers: true,
            table: None,
            mapping: None,
            summary: None,
            empty: false,
            allow_empty,
            dismiss: false,
            picker,
            host,
            pending: None,
            held: None,
            picker_error: None,
        }
    }

    fn release(&mut self) {
        if let (Some(host), Some(path)) = (&self.host, self.held.take()) {
            host.release(&path);
        }
    }

    fn file(&mut self, ui: &mut Ui) {
        if self.allow_empty {
            ui.radio_value(&mut self.empty, false, "Import an employee file");
            ui.radio_value(&mut self.empty, true, "Start with an empty chart");
            if self.empty {
                return;
            }
        }
        ui.label("Employee file");
        ui.add(egui::TextEdit::singleline(&mut self.path).hint_text("CSV, TSV or XLSX file path").char_limit(4096).desired_width(f32::INFINITY));
        if (self.picker.is_some() || self.host.is_some()) && ui.add_enabled(self.pending.is_none(), egui::Button::new("Browse…")).clicked() {
            self.picker_error = None;
            if let Some(host) = &self.host {
                self.pending = Some(host.choose(ui.ctx(), Want::EmployeeTable));
            } else if let Some(picker) = self.picker.clone() {
                let (send, rx) = mpsc::channel();
                let ctx = ui.ctx().clone();
                match std::thread::Builder::new().name("diacraft-employee-file".into()).spawn(move || {
                    // The wizard may close while the system chooser is open.
                    let _ = send.send(picker());
                    ctx.request_repaint();
                }) {
                    Ok(_) => self.pending = Some(rx),
                    Err(e) => self.picker_error = Some(e.to_string()),
                }
            }
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(path) => {
                    self.pending = None;
                    if let Some(path) = path {
                        self.release();
                        if let Some(name) = path.to_str() {
                            self.path = name.into();
                        } else {
                            self.path.clear();
                            self.picker_error = Some("The selected file name is not valid text.".into());
                        }
                        if self.host.is_some() {
                            self.held = Some(path);
                        }
                    }
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.picker_error = Some("The file chooser closed.".into());
                }
            }
        }
        if let Some(e) = &self.picker_error {
            ui.label(e);
        }
        ComboBox::from_label("Format").selected_text(self.format.unwrap_or("From extension")).show_ui(ui, |ui| {
            ui.selectable_value(&mut self.format, None, "From extension");
            for f in ["csv", "tsv", "xlsx"] {
                ui.selectable_value(&mut self.format, Some(f), f.to_uppercase());
            }
        });
    }

    fn table_choices(&mut self, ui: &mut Ui) {
        let Some(source) = &self.source else { return };
        let choices = source.source.choices();
        ComboBox::from_label("Table").selected_text(choices.get(self.choice).map_or("", |c| c.name.as_str())).show_ui(ui, |ui| {
            for (i, c) in choices.iter().enumerate() {
                let label = match c.kind {
                    SourceKind::Text => c.name.clone(),
                    SourceKind::Worksheet => format!("Sheet · {}", c.name),
                    SourceKind::NamedRange => {
                        format!("Range · {} · {} ({})", c.name, c.sheet.as_deref().unwrap_or(""), c.scope.as_deref().unwrap_or("workbook"))
                    }
                };
                ui.selectable_value(&mut self.choice, i, label);
            }
        });
        ui.checkbox(&mut self.headers, "First row contains column headings");
    }

    fn choose_fields(&mut self, ui: &mut Ui) {
        let (Some(table), Some(map)) = (&self.table, &mut self.mapping) else {
            return;
        };
        let names = &table.headers;
        for (text, index) in [("Employee identifier", &mut map.identifier), ("Reports to", &mut map.reports_to), ("Display name", &mut map.name)] {
            ComboBox::from_label(text).selected_text(label(names, *index)).show_ui(ui, |ui| {
                for i in 0..names.len() {
                    ui.selectable_value(index, i, label(names, i));
                }
            });
        }
        ComboBox::from_label("Display title").selected_text(map.title.map_or_else(|| "None".into(), |i| label(names, i))).show_ui(ui, |ui| {
            ui.selectable_value(&mut map.title, None, "None");
            for i in 0..names.len() {
                ui.selectable_value(&mut map.title, Some(i), label(names, i));
            }
        });
        ui.label("Include in Shape Data");
        egui::ScrollArea::vertical().max_height(148.0).show(ui, |ui| {
            for i in 0..names.len() {
                let mut selected = map.properties.contains(&i);
                if ui.checkbox(&mut selected, label(names, i)).changed() {
                    if selected {
                        map.properties.push(i);
                    } else {
                        map.properties.retain(|n| *n != i);
                    }
                }
            }
        });
    }
}

fn label(names: &[String], i: usize) -> String {
    format!("{} · {}", i + 1, names.get(i).map_or("", String::as_str))
}

fn defaults(table: &Table) -> Mapping {
    let exact = |words: &[&str]| words.iter().find_map(|s| table.field(s).ok());
    let identifier = exact(&["Identifier", "ID", "Position", "Name"]).unwrap_or(0);
    let name = exact(&["Name"]).unwrap_or(identifier);
    let reports_to = exact(&["Reports To", "Manager", "Supervisor"]).unwrap_or(1);
    let title = exact(&["Title"]);
    let mut properties = vec![identifier, name];
    properties.extend(title);
    properties.sort_unstable();
    properties.dedup();
    Mapping { identifier, reports_to, name, title, properties }
}

impl Drop for Import {
    fn drop(&mut self) {
        if let (Some(rx), Some(host)) = (&self.pending, &self.host)
            && let Ok(Some(path)) = rx.try_recv()
        {
            host.release(&path);
        }
        self.release();
    }
}

impl Body for Import {
    fn show(&mut self, ui: &mut Ui) {
        match self.step {
            Step::Source => self.file(ui),
            Step::Table => self.table_choices(ui),
            Step::Mapping => self.choose_fields(ui),
            Step::Pages => {
                if let Some(p) = &self.summary {
                    ui.label(format!("{} employees across {} {}.", p.employees, p.pages, if p.pages == 1 { "page" } else { "pages" }));
                }
                ui.label("Place each executive and their reports on a separate page.");
            }
            Step::Decision => {
                if let Some(p) = &self.summary {
                    ui.label(format!("Missing supervisors: {}. Employees in or reporting into a cycle: {}.", p.missing, p.unreachable));
                    ui.label(format!("Create {} positions from the branches that can be placed?", p.employees));
                }
                if ui.button("No").clicked() {
                    self.dismiss = true;
                }
            }
        }
    }

    fn choosing_file(&self) -> bool {
        self.pending.is_some()
    }
    fn dismiss(&self) -> bool {
        self.dismiss
    }

    fn forward_label(&self) -> &'static str {
        match self.step {
            Step::Source if self.empty => "Finish",
            Step::Pages => "Finish",
            Step::Decision => "Yes",
            _ => "Next",
        }
    }

    fn back(&mut self) -> bool {
        self.step = match self.step {
            Step::Source => return false,
            Step::Table => Step::Source,
            Step::Mapping => Step::Table,
            Step::Pages => Step::Mapping,
            Step::Decision => Step::Pages,
        };
        true
    }
    fn advance(&mut self) -> Result<Option<Value>, String> {
        match self.step {
            Step::Source if self.empty => return Ok(Some(json!({"empty":true}))),
            Step::Source => {
                let source = org_import::open_source(&self.path, self.format).map_err(|e| e.to_string())?;
                self.source = Some(source);
                self.choice = 0;
                self.step = Step::Table;
            }
            Step::Table => {
                let source = self.source.as_ref().ok_or("Choose an employee file.")?;
                let table = source.table(self.choice, self.headers).map_err(|e| e.to_string())?;
                if self.table.as_ref() != Some(&table) {
                    self.mapping = Some(defaults(&table));
                }
                self.table = Some(table);
                self.step = Step::Mapping;
            }
            Step::Mapping => {
                self.summary = Some(
                    org_import::preview(self.table.as_ref().ok_or("Select a table.")?, self.mapping.as_ref().ok_or("Map the columns.")?)
                        .map_err(|e| e.to_string())?,
                );
                self.step = Step::Pages;
            }
            Step::Pages if self.summary.as_ref().is_some_and(Preview::needs_decision) => self.step = Step::Decision,
            Step::Pages | Step::Decision => {
                return Ok(Some(
                    json!({"input":{"path":self.path,"format":self.format,"choice":self.choice,"headers":self.headers,"mapping":self.mapping,
                    "fingerprint":self.source.as_ref().map(|s|&s.fingerprint),"disconnected":if self.step==Step::Decision {"yes"} else {"reject"}}}),
                ));
            }
        }
        Ok(None)
    }
}

impl DiacraftApp {
    pub fn with_employee_picker(mut self, picker: crate::FilePicker) -> Self {
        self.ui.new_page.employee_picker = Some(picker);
        self
    }

    pub(crate) fn open_employee_import(&mut self) {
        let Some(page) = self.current_page() else { return };
        let Some(doc) = self.session.document() else { return };
        let units = Units::of_page(doc, page);
        self.ui.new_page.wizard = Setup::new(self, "organization_chart_wizard", units, Some((page, self.session.revision())));
    }

    pub(crate) fn finish_employee_import(&mut self, page: u32, revision: u64, completion: Value) -> Result<(), String> {
        if self.session.revision() != revision {
            return Err("The drawing changed. Reopen Import to use the current drawing.".into());
        }
        let mut input = completion.get("input").cloned().ok_or("Employee input is missing.")?;
        let object = input.as_object_mut().ok_or("The employee input is not an object.")?;
        object.insert("page".to_owned(), json!(page));
        let answer = self.execute("orgchart.import", &input).map_err(|e| e.to_string())?;
        if let Some(page) = answer["pages"].as_array().and_then(|pages| pages.first()).and_then(Value::as_u64).and_then(|p| u32::try_from(p).ok()) {
            self.ui.page = Some(page);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use diacraft_engine::Session;
    use serde_json::json;

    use super::DiacraftApp;

    #[test]
    fn a_completion_whose_input_is_not_an_object_is_refused_and_not_a_panic() {
        let mut app = DiacraftApp::new(Session::new(), None);
        app.execute("file.new", &json!({})).expect("a drawing");
        let revision = app.session.revision();
        for input in [json!("x"), json!(3), json!(null)] {
            let result = app.finish_employee_import(1, revision, json!({"input": input}));
            assert!(result.is_err(), "{input:?}");
        }
    }
}
