//! The stencils a session holds open for editing: their listing made again from their documents, and the file and the title they stand on (-8).

use std::path::{Path, PathBuf};

use super::DocId;
use crate::Session;
use crate::error::shown;
use crate::stencil::Remade;

/// Where the file at `path` is, links followed, as the open stencils name their files.
fn place_of(path: &Path) -> PathBuf {
    if crate::memfs::active() { path.to_path_buf() } else { std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()) }
}

impl Session {
    /// **The one helper that makes the listing of an editable stencil again from its document**: a command that changed the stencil's document (a master that was renamed,
    /// deleted, added or drawn, an undo of one) leaves the listing to it, so that `stencil.list`, `shape.drop`, Quick Shapes and search read what the stencil holds now. The stencil keeps its
    /// id, its place in the list and the file it stands on. It makes nothing when the listing is of the document already, which costs one comparison, and nothing for an id that is no
    /// stencil open for editing. [`Session::in_document`] calls it after every command that runs in a stencil, so a command that runs there through it never calls this itself.
    pub(crate) fn relist_stencil(&mut self, id: &str) {
        let Some(doc) = self.document_of(&DocId::Stencil(id.to_owned())) else { return };
        let Some(current) = self.stencils().get(id) else { return };
        if current.is_of(&doc) {
            return;
        }
        let file = Remade {
            name: None,
            canonical: current.file_path().map(Path::to_path_buf),
            file_bytes: current.file_bytes(),
            stamp: current.stamp(),
            memory_bytes: 0,
        };
        let remade = current.remade(&doc, file);
        self.stencils_mut().replace(remade);
    }

    /// [`Session::relist_stencil`] after a save: the stencil stands on the file the save wrote (its place, its size and how it looked), and is called by the title its document holds, which a Save As
    /// made the file's name. The listing is made again whatever the document is.
    pub(crate) fn refile_stencil(&mut self, id: &str) {
        let docid = DocId::Stencil(id.to_owned());
        let Some(doc) = self.document_of(&docid) else { return };
        let Some(current) = self.stencils().get(id) else { return };
        let source = self.state_of(&docid).and_then(|state| state.source.as_ref()).filter(|file| file.is_named());
        let title = Some(doc.title.trim()).filter(|t| !t.is_empty()).map(shown);
        let file = Remade {
            name: title.clone(),
            canonical: source.map(|file| place_of(file.path())).or_else(|| current.file_path().map(Path::to_path_buf)),
            file_bytes: source.map_or_else(|| current.file_bytes(), |file| u64::try_from(file.bytes().len()).unwrap_or(u64::MAX)),
            stamp: source.and_then(|file| file.stamp()).or_else(|| current.stamp()),
            memory_bytes: 0,
        };
        let remade = current.remade(&doc, file);
        self.stencils_mut().replace(remade);
        if let Some(title) = title {
            self.retitle_side(&docid, title);
        }
    }

    /// Calls the side document `id` by `title` from now on, as `document.list` and the window say it.
    pub(crate) fn retitle_side(&mut self, id: &DocId, title: String) {
        if let Some(slot) = self.side.slot_mut(id) {
            slot.info.title = title;
        }
    }
}

#[cfg(test)]
mod tests;
