//! File > New keeps the selected template and units until the person finishes. The drawing
//! behind setup remains usable after Back, Cancel or an error. Command callers never enter here.

use std::sync::{
    Arc,
    mpsc::{self, Receiver, TryRecvError},
};

use diacraft_engine::{
    startup_wizard::{Prepared, Progress, StartupWizard},
    stencil::Units,
    template,
};
use egui::{Context, Id};
use serde_json::{Value, json};

use crate::{app::DiacraftApp, save::Then, state::BackstagePage, theme::Tokens};

pub(crate) struct Setup {
    spec: &'static template::TemplateSpec,
    body: Box<dyn Body>,
    units: Units,
    pub(super) error: Option<String>,
    job: Option<Job>,
    /// Ribbon imports are one undoable edit to the original page and drawing.
    existing: Option<(u32, u64)>,
    scope: diacraft_engine::file_access::ScopeHandle,
}

struct Job {
    progress: Arc<Progress>,
    revision: u64,
    done: Receiver<diacraft_engine::Result<Prepared>>,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.progress.cancel();
    }
}

impl Setup {
    pub(crate) fn new(app: &DiacraftApp, id: &str, units: Units, existing: Option<(u32, u64)>) -> Option<Self> {
        let spec = template::find(id)?;
        let kind = StartupWizard::for_template(spec)?;
        let body: Box<dyn Body> = match kind {
            StartupWizard::OrganizationChart => {
                Box::new(crate::org_import::Import::new(existing.is_none(), app.ui.new_page.employee_picker.clone(), app.hosting.host.clone()))
            }
            other => Box::new(other),
        };
        Some(Self {
            spec,
            body,
            units: spec.start(units).units,
            error: None,
            job: None,
            existing,
            scope: diacraft_engine::file_access::ScopeHandle::capture(),
        })
    }

    /// Feature dialogs supply {input: ...} here once their source and mapping are ready.
    fn parameters(&self, completion: Value) -> Value {
        json!({"template": self.spec.id, "units": self.units.word(), "wizard": completion})
    }
}

/// Each feature keeps its own Rust controls and draft. Advancing returns no completion while
/// another screen remains. On its last screen it returns {input: ...} for its engine command.
pub(crate) trait Body: Send {
    fn show(&mut self, ui: &mut egui::Ui);
    fn dismiss(&self) -> bool {
        false
    }
    fn choosing_file(&self) -> bool {
        false
    }
    fn forward_label(&self) -> &'static str {
        "Finish"
    }
    fn back(&mut self) -> bool {
        false
    }
    fn advance(&mut self) -> Result<Option<Value>, String>;
}

// The installed host can finish a template page while its feature-specific builder is absent.
impl Body for StartupWizard {
    fn show(&mut self, ui: &mut egui::Ui) {
        ui.label(match self {
            StartupWizard::OrganizationChart => "Import employee data.",
            StartupWizard::DrillDown => "Data selection is unavailable in this build. Finish to start an empty drill-down diagram.",
            StartupWizard::SpacePlan => "Room setup is unavailable in this build. Finish to start an empty space plan.",
            StartupWizard::SiteMap => "Site discovery is unavailable in this build. Finish to start an empty site map.",
        });
    }

    fn advance(&mut self) -> Result<Option<Value>, String> {
        Ok(Some(json!({"empty": true})))
    }
}

impl DiacraftApp {
    pub fn choosing_employee_file(&self) -> bool {
        self.ui.new_page.wizard.as_ref().is_some_and(|s| s.body.choosing_file())
    }

    /// Whether a real File > New operation is running; the user may cancel it before installation.
    pub fn wizard_working(&self) -> bool {
        self.ui.new_page.wizard.as_ref().is_some_and(|setup| setup.job.is_some())
    }

    pub(crate) fn close_wizard(&mut self) {
        self.ui.new_page.wizard = None;
        if matches!(self.saving.asking, Some(Then::FinishWizard(_))) {
            self.saving.asking = None;
        }
        if matches!(self.saving.after, Some(Then::FinishWizard(_))) {
            self.saving.after = None;
        }
        self.cancel_background("diacraft-wizard");
    }

    pub(crate) fn wizard_dialog(&mut self, ctx: &Context, t: Tokens) {
        // The save flow has its own modal controls (including Escape) and asynchronous pickers.
        if self.prompt_open() || self.saving.after.is_some() || self.name_card_open() || self.opening_now().is_some() {
            return;
        }
        let Some(mut setup) = self.ui.new_page.wizard.take() else { return };
        let working = setup.job.is_some();
        let (mut back, mut cancel, mut finish) = (false, false, false);
        egui::Modal::new(Id::unique("template_setup")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 60.0).clamp(180.0, 400.0));
            ui.heading(setup.spec.name);
            ui.add_space(6.0);
            if let Some(job) = &setup.job {
                let (message, can_stop) = job.progress.status();
                ui.horizontal_wrapped(|ui| {
                    ui.spinner();
                    let stopping = job.progress.stop_requested();
                    ui.label(if stopping {
                        "Stopping…"
                    } else if message.is_empty() {
                        "Creating the drawing…"
                    } else {
                        &message
                    });
                    if can_stop {
                        let button = ui.add_enabled(!stopping, egui::Button::new("Stop"));
                        self.note("wizard.stop", button.rect, !stopping);
                        if button.clicked() {
                            job.progress.request_stop();
                        }
                    }
                });
            } else {
                setup.body.show(ui);
            }
            if let Some(error) = &setup.error {
                ui.label(error);
            }
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                for (key, label, pressed) in [
                    ("wizard.back", "Back", &mut back),
                    ("wizard.cancel", "Cancel", &mut cancel),
                    ("wizard.finish", setup.body.forward_label(), &mut finish),
                ] {
                    let enabled = !working || key == "wizard.cancel";
                    let button = ui.add_enabled(enabled, egui::Button::new(label));
                    self.note(key, button.rect, enabled);
                    *pressed = button.clicked();
                }
            });
        });
        cancel |= setup.body.dismiss();
        cancel |= ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        if back {
            if setup.body.back() {
                setup.error = None;
                self.ui.new_page.wizard = Some(setup);
            } else if setup.existing.is_none() {
                self.ui.backstage = Some(BackstagePage::New);
            }
            return;
        }
        if cancel {
            self.close_wizard();
            self.ui.backstage = None;
            // A first-screen cancellation with no previous drawing leaves the selected empty page.
            // The start's drawing with nothing done to it counts as none: the revision it was made at, no file, no change, no stencil file, and exactly the built-in stencils a
            // blank drawing opens, as the catalogue's entry for it says (so a change of that list is no change here). A person who opened or closed a stencil has begun to work in it.
            let untouched_start = self.ui.new_page.initial_blank == Some(self.session.revision())
                && self.session.path().is_none()
                && !self.is_dirty()
                && self.session.stencils().open_builtins() == template::BLANK.default_start().stencils
                && self.session.stencils().iter().next().is_none();
            if setup.existing.is_none()
                && (self.session.document().is_none() || untouched_start)
                && let Err(error) = self.execute("file.new", &json!({"template":setup.spec.id,"units": setup.units.word()}))
            {
                self.set_notice(&error.to_string());
            }
        } else if finish {
            match setup.scope.clone().run_beneath(|| setup.body.advance()) {
                Ok(Some(completion)) => {
                    if let Some((page, revision)) = setup.existing {
                        if let Err(error) = setup.scope.clone().run_beneath(|| self.finish_employee_import(page, revision, completion)) {
                            setup.error = Some(error);
                            self.ui.new_page.wizard = Some(setup);
                        }
                    } else {
                        let params = setup.parameters(completion);
                        self.ui.new_page.wizard = Some(setup);
                        self.ask_then(ctx, Then::FinishWizard(Arc::new(params)));
                    }
                }
                advanced => {
                    setup.error = advanced.err();
                    self.ui.new_page.wizard = Some(setup);
                }
            }
        } else {
            if let Some(job) = &setup.job {
                let outcome = match job.done.try_recv() {
                    Ok(_) if self.session.revision() != job.revision => {
                        Some(Err("The current drawing changed. Choose Finish to try again.".to_owned()))
                    }
                    Ok(done) => Some(done.and_then(|ready| self.session.accept_wizard(ready)).map_err(|error| error.to_string())),
                    Err(TryRecvError::Disconnected) => Some(Err("Drawing creation stopped. Choose Finish to try again.".to_owned())),
                    Err(TryRecvError::Empty) => None,
                };
                match outcome {
                    Some(Ok(result)) => {
                        self.began_new_drawing(&result);
                        return;
                    }
                    Some(Err(error)) => {
                        setup.job = None;
                        setup.error = Some(error);
                        ctx.request_repaint();
                    }
                    None => {}
                }
            }
            self.ui.new_page.wizard = Some(setup);
        }
    }

    pub(crate) fn finish_wizard(&mut self, ctx: &Context, params: Arc<Value>) {
        let Some(setup) = &mut self.ui.new_page.wizard else { return };
        if self.ui.new_page.wizard_worker.upgrade().is_some() {
            setup.error = Some("An earlier setup is still stopping. Choose Finish to try again.".to_owned());
            return;
        }
        // Cancel drops the receiver. At most one worker may outlive a cancelled setup.
        let worker = Arc::new(());
        self.ui.new_page.wizard_worker = Arc::downgrade(&worker);
        let (send, done) = mpsc::channel();
        let wake = ctx.clone();
        setup.error = None;
        let progress = Arc::new(Progress::default());
        setup.job = Some(Job { progress: Arc::clone(&progress), revision: self.session.revision(), done });
        ctx.request_repaint();
        let scope = setup.scope.clone();
        if let Err(error) = self.run_in_background("diacraft-wizard", move || {
            let result = scope.run_beneath(|| Prepared::create(Arc::unwrap_or_clone(params), progress));
            drop(worker);
            // The person may already have cancelled or switched drawings.
            let _ = send.send(result);
            wake.request_repaint();
        }) && let Some(setup) = &mut self.ui.new_page.wizard
        {
            setup.job = None;
            setup.error = Some(error.to_string());
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use super::*;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn wizard_host_stop_keeps_listening_for_the_completed_result() {
        let mut existing = diacraft_engine::Session::new();
        existing.execute("file.new", &json!({"template":"basic_flowchart"})).unwrap();
        let mut app = DiacraftApp::new(existing, None);
        let mut setup = Setup::new(&app, "organization_chart_wizard", Units::Metric, None).unwrap();
        let progress = Arc::new(Progress::default());
        progress.report("Scanning a controlled source", true);
        let (send, done) = mpsc::channel();
        setup.job = Some(Job { progress: progress.clone(), revision: app.session.revision(), done });
        app.ui.new_page.wizard = Some(setup);
        let mut w = egui_kittest::Harness::builder().with_size([800.0, 600.0]).build_eframe(|_| app);
        w.step();
        w.get_by_label("Scanning a controlled source");
        w.get_by_label("Stop").click();
        w.step();
        w.step();
        assert!(progress.stop_requested() && !progress.cancelled());
        assert!(w.state().wizard_working());
        assert_eq!(w.state().session().stencils().open_builtins(), ["flowchart", "cross-functional"]);
        let ready = Prepared::create(json!({"template":"organization_chart_wizard","wizard":{"empty":true}}), progress).unwrap();
        assert!(send.send(Ok(ready)).is_ok());
        w.step();
        assert!(!w.state().wizard_working());
        assert_eq!(w.state().session().stencils().open_builtins(), ["orgchart"]);
    }
}
