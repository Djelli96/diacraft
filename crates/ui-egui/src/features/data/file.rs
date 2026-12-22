//! What the Data Selector (`data_selector.rs`) and Quick Import (`quick_import.rs`) share: the box that holds a file's path, with the files used
//! before and Browse...; the kind of a file told by its name; `data.preview` as the window reads it; and the External Data window, which an import brings up.
//!
//! **The window opens no file.** A path typed or chosen is read by the engine's commands (`data.preview`, `data.import`), which hold it to their caps. In the browser there is no path: the page's
//! chooser puts the file's bytes in the engine's memory under a name (`file_host.rs`), and the box lets the file go when the dialog does.


/// The most characters a path box takes.
const PATH_MAX: usize = 4_096;

/// The command of the External Data window. The window task that builds it names it so.
const SHOW_EXTERNAL_DATA: &str = "window.externalData";

/// What the box says when there is no chooser to open.
const NO_CHOOSER: &str = "Browse needs a file dialog, which this build does not have: type the path of the file.";

/// A file the browser holds in memory, and the page that holds it.
type Held = (Arc<dyn FileHost>, PathBuf);

impl DiacraftApp {
    /// Gives the window the native choosers of the files a data set is read from.
    #[must_use]
    pub fn with_data_pickers(mut self, pickers: DataPickers) -> DiacraftApp {
        self.ui.data.pickers = Some(pickers);
        self
    }

    /// `window.quickImport` and `window.dataSelector`: opens the one `id` names, or closes it with `close`.
    pub(crate) fn data_import_command(&mut self, id: &str, close: bool) {
        match (id == "window.quickImport", close) {
            (true, false) => self.open_quick_import(),
            (true, true) => self.close_quick_import(),
            (false, false) => self.open_data_selector(),
            (false, true) => self.close_data_selector(),
        }
    }

    /// Opens the chooser of a file for `wanted`, which answers into `field`: the host's in the browser, else the desktop's on a thread.
    pub(crate) fn browse_data_file(&mut self, ctx: &egui::Context, field: &mut PathBox, wanted: Wanted) -> Result<(), String> {
        if field.choosing() {
            return Ok(());
        }
            return Ok(());
        }
        let Some(picker) = self.ui.data.pickers.as_ref().map(|p| p.of(wanted)) else { return Err(NO_CHOOSER.to_owned()) };
        Ok(())
    }

    /// A file was imported: it is offered again, and on the desktop the list is kept with the settings, unless the browser holds the file.
    pub(crate) fn imported_data_file(&mut self, field: &PathBox) {
        if field.held.is_none() {
            self.ui.data.recent.remember(field.path.trim());
            self.keep_data_files();
        }
    }

    /// Brings up the External Data window after an import, when this build has it.
    pub(crate) fn show_external_data(&mut self) {
        if crate::commands::find_ui_command(SHOW_EXTERNAL_DATA).is_none() {
            return;
        }
        if let Err(error) = self.execute(SHOW_EXTERNAL_DATA, &json!({"shown": true})) {
            self.set_notice(&words(&error));
        }
    }
}

/// The words of a refused command as a person reads them.
pub(crate) fn words(error: &EngineError) -> String {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg.clone(),
        other => other.to_string(),
    }
}

/// The name of the file at `path` for a sentence.
pub(crate) fn name_of(path: &str) -> String {
    Path::new(path).file_name().map_or_else(|| "the file".to_owned(), |n| n.to_string_lossy().into_owned())
}

/// What the file says to `data.preview` with `params`. An `Err` is words for the person: the file could not be read at all, or what was asked is no table of it.
pub(crate) fn preview(app: &mut DiacraftApp, params: &Value) -> Result<Preview, String> {
    let answer = app.execute("data.preview", params).map_err(|e| words(&e))?;
    let mut preview = Preview::of(&answer);
    if let Some(refusal) = preview.refusal.take() {
        let name = name_of(params["path"].as_str().unwrap_or_default());
        preview.refusal = Some(format!("{name}: {refusal}"));
    }
    Ok(preview)
}

