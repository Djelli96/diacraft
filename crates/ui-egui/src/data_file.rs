use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use diacraft_engine::{EngineError, guard};
use serde_json::{Value, json};

use crate::FilePicker;
use crate::app::DiacraftApp;
use crate::file_host::{FileHost, Want};
use crate::theme::{self, Tokens, size};
use crate::widgets;
    fn takes(self, path: &str) -> bool {
    fn of(&self, wanted: Wanted) -> FilePicker {
    fn remember(&mut self, path: &str) {
/// A chooser that is open: the page that will answer it in the browser, and where the answer comes.
type Choosing = (Option<Arc<dyn FileHost>>, Receiver<Option<PathBuf>>);
pub(crate) struct HeldFile(Held);
    held: Option<Held>,
    choosing: Option<Choosing>,
}

    fn release(&mut self) {
        let Some((host, rx)) = &self.choosing else { return Ok(false) };
        let chosen = match rx.try_recv() {
            Ok(chosen) => chosen,
            Err(TryRecvError::Empty) => return Ok(false),
            Err(TryRecvError::Disconnected) => {
                self.choosing = None;
                return Err(chooser_closed().to_owned());
            }
        };
        let host = host.clone();
        self.choosing = None;
        let Some(path) = chosen else { return Ok(false) };
        // A chooser that has answered and whose answer nobody took still holds a file.
        if let Some((Some(host), rx)) = &self.choosing
            && let Ok(Some(path)) = rx.try_recv()
        {
            host.release(&path);
        }
        self.release();
    }
}
impl Preview {
    fn of(answer: &Value) -> Preview {
    match error {
    pub(crate) selector: Option<Box<crate::data_selector::Selector>>,
    pub(crate) quick: Option<Box<crate::quick_import::Quick>>,
    pickers: Option<DataPickers>,
        if let Some(host) = self.hosting.host.clone() {
            let rx = host.choose(ctx, wanted.want());
            field.choosing = Some((Some(host), rx));
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = std::thread::Builder::new().name("diacraft-data-file".into()).spawn(move || {
            // A chooser that failed answers nothing, so that the box says it closed: an answer of no file would look like Cancel.
            if let Ok(chosen) = guard::catch_panic(|| picker()) {
                // The dialog may have closed meanwhile: there is nobody to answer.
                let _ = tx.send(chosen);
            }
            wake.request_repaint();
        });
        spawned.map_err(|e| format!("The file dialog could not be started: {e}"))?;
        field.choosing = Some((None, rx));
#[cfg(test)]
mod tests {
    use serde_json::json;

}
