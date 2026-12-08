//! The four built-in templates with interactive setup. File paths and other catalogue entries
//! never select a wizard. Only File > New opens one; the command accepts its completed input.

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

use serde_json::Value;

use crate::error::bad;
use crate::{Result, template::TemplateSpec};

/// The worker publishes a short status and advertises Stop only during an interruptible
/// phase. Stop asks the builder to return its partial result. Cancel discards the operation.
#[derive(Default)]
pub struct Progress {
    cancelled: AtomicBool,
    stop: AtomicBool,
    display: Mutex<(String, bool)>,
}

impl Progress {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }
    pub fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
    pub fn stop_requested(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }

    pub fn request_stop(&self) {
        let display = self.display.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if display.1 {
            self.stop.store(true, Ordering::Release);
        }
    }

    /// For a feature worker. Only bounded display text crosses to the window.
    pub fn report(&self, message: &str, can_stop: bool) {
        *self.display.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = (crate::shown(message, 160), can_stop);
    }

    pub fn status(&self) -> (String, bool) {
        self.display.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }
}

/// A completed File > New operation waiting for the window. Dropping it cancels the
/// replacement. Its session accounts for the new drawing while the old one is still open.
pub struct Prepared {
    pub(crate) session: crate::Session,
    pub(crate) params: Value,
    pub(crate) result: Value,
}

impl Prepared {
    /// Execute the same command as a headless caller before touching the active session.
    pub fn create(params: Value, progress: Arc<Progress>) -> Result<Self> {
        if params.get("wizard").is_none() {
            return Err(bad("file.new", "expected completed wizard parameters"));
        }
        let mut session = crate::Session::new();
        session.wizard_progress = Some(progress);
        if session.wizard_cancelled() {
            return Err(crate::error::failed("file.new", "Drawing creation was cancelled."));
        }
        let result = session.execute("file.new", &params)?;
        Ok(Self { session, params, result })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartupWizard {
    OrganizationChart,
    DrillDown,
    SpacePlan,
    SiteMap,
}

impl StartupWizard {
    /// Match the catalogue's canonical id after discovery has resolved the name and stencils.
    pub fn for_template(spec: &TemplateSpec) -> Option<Self> {
        match spec.id {
            "organization_chart_wizard" => Some(Self::OrganizationChart),
            "drill_down_diagram" => Some(Self::DrillDown),
            "space_plan" => Some(Self::SpacePlan),
            "web_site_map" => Some(Self::SiteMap),
            _ => None,
        }
    }

    /// The feature owns this command, including validation, units and its editable output.
    /// Callers supply only its parameters. They cannot select another command to run.
    pub fn command(self) -> &'static str {
        match self {
            Self::OrganizationChart => "orgchart.import",
            Self::DrillDown => "drilldown.create",
            Self::SpacePlan => "spaceplan.setup",
            Self::SiteMap => "sitemap.create",
        }
    }
}

/// A page-only finish or completed input to the template's own diagram builder.
pub(crate) enum Completion<'a> {
    Empty,
    Input(&'static crate::CommandSpec, &'a Value),
}

impl StartupWizard {
    pub(crate) fn completion(self, value: &Value) -> Result<Completion<'_>> {
        const ID: &str = "file.new";
        let invalid = || bad(ID, "wizard must contain either empty: true or one input object");
        let object = value.as_object().filter(|object| object.len() == 1).ok_or_else(invalid)?;
        if object.get("empty").and_then(Value::as_bool) == Some(true) {
            return Ok(Completion::Empty);
        }
        let input = object.get("input").filter(|value| value.is_object()).ok_or_else(invalid)?;
        // This is a command envelope, not a file format. Source readers own their byte and row
        // limits. The journal's bounded walk caps in-memory input before a builder sees it.
        const INPUT_BYTES: usize = 4 * 1024 * 1024;
        if crate::journal::entry_bytes(ID, input, INPUT_BYTES) > INPUT_BYTES {
            return Err(bad(ID, "wizard input exceeds the 4 MiB parameter budget"));
        }
        let command = crate::find_command(self.command())
            .ok_or_else(|| crate::error::failed(ID, format!("This build does not provide {}.", self.command())))?;
        Ok(Completion::Input(command, input))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use super::*;
    use serde_json::json;

    #[test]
    fn wizard_host_dispatch_uses_four_exact_catalogue_entries() {
        let routes: Vec<_> =
            crate::template::registered().iter().filter_map(|spec| StartupWizard::for_template(spec).map(|kind| (spec.id, kind.command()))).collect();
        assert_eq!(routes.len(), 4);
        for pair in [
            ("organization_chart_wizard", "orgchart.import"),
            ("drill_down_diagram", "drilldown.create"),
            ("space_plan", "spaceplan.setup"),
            ("web_site_map", "sitemap.create"),
        ] {
            assert!(routes.contains(&pair));
        }
        for input in [
            Value::Null,
            json!({}),
            json!({"empty":false}),
            json!({"empty":true,"input":{}}),
            json!({"input":[]}),
            json!({"input":{"records":"x".repeat(4*1024*1024)}}),
        ] {
            assert!(StartupWizard::SpacePlan.completion(&input).is_err());
        }
    }

    #[test]
    fn wizard_host_refuses_unavailable_or_unrelated_builders_before_replacement() {
        let mut s = crate::Session::new();
        s.execute("file.new", &json!({})).unwrap();
        s.execute("page.rename", &json!({"id":1,"name":"Original"})).unwrap();
        let original = s.document().unwrap().clone();
        for params in [
            json!({"wizard":{"empty":true}}),
            json!({"template":"organization_chart","wizard":{"empty":true}}),
            json!({"template":"absent.diacraft-template","wizard":{"empty":true}}),
            json!({"template":"organization_chart_wizard","wizard":{"command":"page.add","input":{"name":"Other"}}}),
        ] {
            assert!(s.execute("file.new", &params).is_err());
            assert_eq!(s.document(), Some(&original));
        }
        if crate::find_command("orgchart.import").is_none() {
            let params = json!({"template":"organization_chart_wizard","wizard":{"input":{"records":[{"name":"Mina"}]}}});
            assert!(s.execute("file.new", &params).unwrap_err().to_string().contains("orgchart.import"));
            assert_eq!(s.document(), Some(&original));
        }
        assert_eq!(s.history().unwrap().undo_len(), 1);
    }

    #[test]
    fn wizard_host_stop_allows_the_site_builder_to_return_its_partial_drawing() {
        // The background completion is real. The site body's seed and HTTP counts have their
        // own fixture; the host must be able to accept a stopped, completed drawing.
        let progress = std::sync::Arc::new(Progress::default());
        progress.request_stop();
        assert!(!progress.stop_requested());
        let ready = Prepared::create(json!({"template":"organization_chart_wizard","wizard":{"empty":true}}), progress.clone()).unwrap();
        ready.session.report_wizard_progress("Scanning documents", true);
        assert_eq!(progress.status(), ("Scanning documents".to_owned(), true));
        progress.request_stop();
        assert!(ready.session.wizard_stop_requested());
        assert!(!ready.session.wizard_cancelled());
        let mut target = crate::Session::new();
        target.accept_wizard(ready).unwrap();
        assert_eq!(target.stencils().open_builtins(), ["orgchart"]);
        progress.cancel();
        assert!(Prepared::create(json!({"template":"organization_chart_wizard","wizard":{"empty":true}}), progress).is_err());
    }

    #[test]
    fn wizard_host_cancelled_result_keeps_the_active_session_and_its_history() {
        use std::sync::Arc;
        let params = json!({"template":"organization_chart_wizard","wizard":{"empty":true}});
        let stop = Arc::new(Progress::default());
        let prepared = Prepared::create(params.clone(), Arc::clone(&stop)).unwrap();
        let mut active = crate::Session::new();
        active.execute("file.new", &json!({})).unwrap();
        active.execute("page.rename", &json!({"id":1,"name":"Keep"})).unwrap();
        let old = active.document().unwrap().clone();
        let journal = active.journal().to_vec();
        stop.cancel();
        assert!(active.accept_wizard(prepared).is_err());
        assert!(Prepared::create(params, stop).is_err());
        assert_eq!(active.journal(), journal);
        assert_eq!(active.document(), Some(&old));
        assert_eq!(active.history().unwrap().undo_len(), 1);
    }

    proptest::proptest! {
        #[test]
        fn wizard_host_extra_envelope_fields_never_select_a_command(key in "[a-z._]{1,80}", value in proptest::prelude::any::<i64>()) {
            let mut object = json!({"empty":true});
            object[key] = json!(value);
            proptest::prop_assert!(StartupWizard::OrganizationChart.completion(&object).is_err());
        }
    }
}
