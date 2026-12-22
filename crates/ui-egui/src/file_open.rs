//! **Nothing here waits on the UI thread.** The Open dialog runs on a thread of its own (`pick_and_open`), and the file is read on
//! another (`open_path`): that thread makes a session of its own and runs `file.open` in it, which reads the file whole, checks it
//! and builds the document. A finished session replaces the outgoing drawing only if it is still the version Open began with. So **a
//! file that cannot be opened leaves the open document exactly as it was**, and a panic in reading is caught on that thread and is
//! a message, not the end of the app. The window shows a plain progress state while the thread works.
//!
//! The dialog itself is the desktop app's (`FilePicker`, given to [`DiacraftApp::with_file_picker`]): this crate depends on no
//! windowing back end. In the browser the window is given a host for files instead (`file_host.rs`): the page chooses the file, and the reading is done on the page's thread a frame after
//! the progress card is drawn, in the same session of its own.
//!
//! A refusal is told in words for a person by its **kind** ([`OpenProblem`]): "is damaged", "is not a drawing file", never a class
//! name and never the reader's own text. Warnings the reader gave go in the list of the status bar (`findings.rs`), not in a dialog.
use crate::control::ControlReply;
use crate::data_file::chooser_closed;
use crate::findings::{self, Finding};
use crate::help::ScreenTips as _;
use crate::theme::{self, Tokens, size};
use crate::widgets;

/// Counts a reading thread while it lives; dropped when the thread ends, however it ends.
struct Reading(Arc<AtomicUsize>);

impl Reading {
    fn begin(count: &Arc<AtomicUsize>) -> Reading {
    reader: Reader,
    job: Option<OpenJob>,
    /// The open dialog, running on its own thread.
    pick: Option<Receiver<Option<PathBuf>>>,
    start: Option<PathBuf>,
    read_notes: (Vec<String>, u64),
    /// How many reading threads are alive, the ones whose opening was cancelled included.
    readers: Arc<AtomicUsize>,
    /// The card of an import over the drawing, and the folder its diagram came from (`open_note.rs`).
    pub(crate) imports: crate::open_note::Imports,
}
            imports: crate::open_note::Imports::default(),
pub fn refusal_words(name: &str, problem: OpenProblem, engine_words: &str) -> String {
                self.opening.pick = self.host_choose(ctx, crate::file_host::Want::Drawing);
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = std::thread::Builder::new().name("diacraft-open-dialog".into()).spawn(move || {
            // A chooser that failed answers nothing, so that the window says it closed: an answer of no file would look like Cancel.
            if let Ok(chosen) = guard::catch_panic(|| picker()) {
                let _ = tx.send(chosen);
            }
            wake.request_repaint();
        });
        match spawned {
            Ok(_) => self.opening.pick = Some(rx),
            Err(e) => self.set_notice(&format!("The file dialog could not be started: {e}")),
    /// Starts a new drawing from the template file at `path`, read on a thread as `open_path` reads a file: `file.new {template: path}` in a session
    /// of its own, so that a template of any size never holds the window. A built-in template is made by `file.new {template: id}` at once, as it is small.
    pub fn new_from_template_file(&mut self, ctx: &Context, path: PathBuf) {
        if let Err(message) = self.start_open(ctx, path, None, OpenKind::NewFromTemplate) {
            self.set_notice(&message);
        }
    }

        // A label being typed is part of the drawing the person is leaving (M1).
                    opened.stencil_notes = crate::stencil_files::reopen(&mut opened.session, &stencils);
    pub fn cancel_open(&mut self) -> bool {
            && let Err(message) = scope.run(|| self.start_open_as(ctx, path, None, OpenKind::Open { edit_template: false }, Origin::Program))
        {
            self.set_notice(&message);
        }
        if let Some(rx) = &self.opening.pick {
            match rx.try_recv() {
                Ok(chosen) => {
                    self.opening.pick = None;
                    if let Some(path) = chosen {
                        // Asks first if the drawing has unsaved changes: a file replaces it without a word otherwise.
                        self.ask_then(ctx, crate::save::Then::Open(path));
                    }
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(POLL),
                Err(TryRecvError::Disconnected) => {
                    self.opening.pick = None;
                    self.set_notice(chooser_closed());
                }
            }
            && self.ui.stencil_files.open_reruns < crate::stencil_host::MOST_RERUNS
            other => other,
        };
        match outcome {
            Ok(opened) => {
                // Apply Theme to New Shapes, the editing languages and the proofing settings are the person's and not the drawing's: the session that replaces this one has them too.
                self.keep_session_settings();
                self.session = opened.session;
                    self.set_drawing_notice(&crate::stencil_files::notes_message(&opened.stencil_notes));
        self.forget_page_setup();
        let total = crate::open_note::sentences_of(result).unwrap_or(total);
                        crate::widgets::dialog_help(ui, "card_opening", None);
            crate::ask::keep_centred(&ctx, modal.response.rect);
#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;

    /// words of a refusal hold no product's name that the owner has not allowed: the label of the Open dialog is the one place).
        assert_eq!(
            refusal_words("a", OpenProblem::NotAPackage, "this is not a drawing file (not_zip): x"),
            refusal_text("a", OpenProblem::NotAPackage)
        );
        assert_eq!(
            refusal_words("a.vdx", OpenProblem::NotAPackage, "this is not a legacy XML drawing"),
            refusal_text("a.vdx", OpenProblem::NotAPackage)
        );
        let failure =
            Failure::Refused(EngineError::CannotOpen { cmd: "file.open".into(), problem: OpenProblem::Damaged, msg: "raw reader text".into() });
    /// two minutes of looks (the window reads no time of its own: `tests/it/clock.rs`).
    /// The brief's case: a panic in reading shows an error, the app goes on, and the old document is kept.
    /// The review's case: an open on a hung network mount left "Opening..." up for ever, and every later Open was told to wait. Cancel lets
    static GATE: AtomicUsize = AtomicUsize::new(0);

    /// L7 of the M3 review (ours: the window takes no edits meanwhile, rather than asking when the file arrives): while a file is being read the
    // ------------------------------------------------------------------------------------- the open thread beside a drawing that is held
        diacraft_engine::memory::set_read_wait(Duration::from_secs(120));
        let script = "ulimit -v 3000000 && exec \"$0\" --exact file_open::tests::cancelled_child --ignored --nocapture --test-threads=1";
        // refused for it, or that took the part of the budget a drawing gave back, is a file that main opens and this does not: the review).
        // Cancel, then Open, while the cancelled thread still parses (`MAX_READERS` lets four live): each read held nothing until it ended, so both were given the whole budget, and
        // two reads of 80,000 shapes were a process of 3.3 GB that aborted under `ulimit -v 3000000`. A read holds the budget while it runs now.
        // read was given the whole budget, and the process, 3.3 GB, aborted under `ulimit -v 3000000` (the review). The ledger of the engine holds the first.
        let script = "ulimit -v 3000000 && exec \"$0\" --exact file_open::tests::window_child --ignored --nocapture --test-threads=1";
        let out = std::process::Command::new("/bin/sh")
            .arg("-c")
            .arg(script)
            .arg(exe)
            .env(CHILD_FIRST, &first)
            .env(CHILD_SECOND, &second)
            .output()
            .unwrap();
}
