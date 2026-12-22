//! Reading a file from disk into memory, bounded, and the file a document was opened from.
//!
//! The one place this crate meets the file system, for `file.open` and the CLI's `oracle`. A path is hostile as the file at its end is: a
//! folder, a device, a pipe and a file that is not there are refused before a byte is read, a file larger than the cap is refused from its
//! size and again from the bytes that really came (it may grow while it is read), and the buffer is reserved with `try_reserve`, so a size
//! that cannot be had is an error and not an abort. **The file is opened without waiting** (`O_NONBLOCK` where the system has it) and what
//! was opened is checked again, so a path that is swapped for a pipe between the check and the open is refused and does not block the
//! caller. No message holds the path or the system's own text, which carries it.
//!
//! **With automation roots in force** ([`crate::file_access`]: the control channel and the MCP server started with `--automation-read-root` or `--automation-write-root`)
//! every function here that is given a path asks first whether the roots let it be read or written, and reads and writes **the real path** that answer gives (the name with
//! its `..` and links followed), so that a link put in the name's place afterwards leads nowhere new; a read also looks at the handle it opened. With none in force (what
//! the person at the window does, and the programs started with no roots) nothing changes: the path is used as it is given.
//!
//! **Where there is no file system (the browser) the file is in memory** ([`crate::memfs`]): every function below that meets the disk meets the store instead, with the same
//! answers and the same refusals, and a link, a folder and a device are things a store does not have.
use std::sync::{Arc, Mutex, OnceLock};
use std::time::SystemTime;

use diacraft_doc::Document;
/// The path is looked at first (`metadata`: a link is followed, so a link to a regular file is read and a link to a folder is not), the file
/// is opened without waiting, and what was opened is looked at again, so that the answer is about the file that is read and not about
/// the one the path named a moment before.
/// The first bytes, at most `most`, of the regular file at `path`: what a look at a file's kind reads ([`crate::drop_kind`]). A file in memory stays, whatever it is read as.
pub fn file_stamp(path: &Path) -> Result<FileStamp, FileError> {
#[cfg(test)]
/// What a file looked like when a session read it or wrote it: its size and its modified time. A save compares it with the file as it is on the
/// disk, and a file that differs has been changed by something else since (of the M3 review).
    len: u64,
    pub fn of(meta: &std::fs::Metadata) -> FileStamp {
    pub fn of_path(path: &Path) -> Option<FileStamp> {
/// Where the link at `path` leads, resolved now; `None` when `path` is not a link (or leads nowhere).
pub fn resolved_link(path: &Path) -> Option<PathBuf> {
    craft_atomic::atomic_write(&real, bytes).map_err(|e| classify_save(&e))
/// The caps the draw.io writer is held to in the calling thread: its own, unless a test holds others ([`with_drawio_caps`]).
/// Runs `work` with the scene writer held to `limits` in the calling thread, as [`with_drawio_caps`] holds the draw.io writer. Test support: `#[doc(hidden)]`, and nothing in the engine
/// calls it.
#[doc(hidden)]
/// The budgets a scene is written within: those the scene reader opens a file within, unless a test holds others ([`with_scene_limits`]).
/// How many files a save, or `file.check_compatibility`, has made in memory in the calling thread. Test support, so that the work of a dry run is held to the save's by a count and not a time: the
/// writer runs once for each, and the save does not make its file twice. `#[doc(hidden)]`: nothing in the engine reads it.
#[doc(hidden)]
/// **The content stamp of a file, made when it is needed** (the design's 4.4): the fingerprint of the model as it was when the drawing was read from a foreign file.
/// * **Pending**: a named VSDX file or `.odg` package just read (armed the `.odg`: a model writer writes the thumbnail and the generator the file had while the stamp says the
///   drawing is the one it held). **The pass that fingerprints the model is not made at the open** (it was a third of the open's time), **and it is not made at a save of the
///   file either** (a drawing that is only saved as VSDX would pay for a stamp nothing reads: the blocker of the re-review). The pending stamp **keeps the document the drawing
pub struct ContentStamp(Option<Arc<StampCell>>);
struct StampCell {
    /// The stamp, or `None` for a content that could not be fingerprinted: set once.
    stamp: OnceLock<Option<Stamp>>,
    /// The document the drawing was read as, kept until the stamp is made from it (and then let go of).
    read: Mutex<Option<Arc<Document>>>,
    pub fn none() -> ContentStamp {
    pub fn known(stamp: Option<Stamp>) -> ContentStamp {
    pub fn pending() -> ContentStamp {
    pub fn read_model(&self) -> Option<Arc<Document>> {
    pub fn is_pending(&self) -> bool {
    pub fn value(&self) -> Option<Stamp> {
    /// An Excalidraw scene, `.excalidraw`: one that a Save As made the drawing's own. It holds one page ([`SceneState`]), the session keeps none of its bytes, and every save writes it whole
pub const EXCALIDRAW_SAVE_TYPE: &str = "excalidraw";

    /// elsewhere by then (of the M3 review). `None` when the path is the file itself.
    target: Option<PathBuf>,
    /// Whether the file has a path of its own: `false` for bytes with no path ([`OpenFile::from_template`]: no command makes such a file now, since a new drawing keeps no file's bytes, NP10),
    /// typed with no extension (the review: it went by the file's name, and an `.odg` called `a.vsdx` was offered the VSDX kinds, which the
    /// engine refuses for it).
    /// The bytes of a package that a drawing with no file yet stands on: they have no path, and `path()` is empty. **No command makes one now**: a new drawing, from a
    pub fn with_odg(mut self, state: OdgState) -> OpenFile {
    pub fn with_native(mut self, state: NativeState) -> OpenFile {
    pub fn with_content_stamp(mut self, stamp: Option<Stamp>) -> OpenFile {
    pub fn with_pending_content_stamp(mut self) -> OpenFile {
    pub fn with_content_stamp_cell(mut self, stamp: ContentStamp) -> OpenFile {
    pub fn content_stamp_cell(&self) -> &ContentStamp {
    pub fn with_drawio(mut self, state: DrawioState) -> OpenFile {
    pub fn with_scene(mut self, state: SceneState) -> OpenFile {
    /// it, so that what the file is called decides nothing. A drawing opened from one is read like any other and is saved **by Save alone, back as a flat file** (plan
    ///): not by Save As, and not as an `.odg` or another type (turning a flat document into a package is not written yet).
    pub fn with_stamp(mut self, stamp: Option<FileStamp>) -> OpenFile {
#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::path::PathBuf;
    fn scratch(name: &str) -> PathBuf {
        use crate::file_access::{Access, AutomationRoots, Refusal, allow, confine};
        assert_eq!(confine(Some(&roots), || read_file(&base.join("in/a.bin"), 100)).unwrap(), b"inside");
        assert!(matches!(
            confine(Some(&roots), || read_file(&base.join("outside/secret.bin"), 100)),
        assert!(matches!(confine(Some(&roots), || file_len(&base.join("outside/secret.bin"))), Err(FileError::Refused(_))));
        // The swap: checked as the file inside, then a link to the file outside put in its place, then opened.
        confine(Some(&roots), || {
        assert_eq!(
            read_opened(&base.join("in/a.bin"), 100).unwrap(),
            b"SECRET",
            "with no roots in force nothing is looked at: the check is the roots'"
        );
        let _ = std::fs::remove_dir_all(&base);
    }
        use crate::file_access::{Access, AutomationRoots, Refusal, confine};
        confine(Some(&roots), || save_file(&inside, b"one", None)).unwrap();
        assert_eq!(std::fs::read(&inside).unwrap(), b"one");
        assert_eq!(confine(Some(&roots), || save_file(&outside, b"two", None)), Err(SaveError::Refused(Refusal::Outside(Access::Write))));
        let target = confine(Some(&roots), || save_target(&base.join("out/sub/c.bin"), None)).unwrap();
        assert_eq!(confine(Some(&roots), || write_target(&target, b"three")), Err(SaveError::Refused(Refusal::Outside(Access::Write))));
        use crate::file_access::{Access, AutomationRoots, Refusal, confine};
        let target = confine(Some(&roots), || save_target(&base.join("out/new.bin"), None)).unwrap();
            confine(Some(&roots), || write_target(&target, b"new")),
        confine(Some(&roots), || write_target(&plain, b"one")).unwrap();
        confine(Some(&roots), || write_target(&plain, b"two")).unwrap();
        use crate::file_access::{AutomationRoots, confine};
        confine(Some(&roots), || save_file(&base.join("out/link.bin"), b"two", Some(&own))).unwrap();
        assert_eq!(confine(Some(&roots), || save_file(&base.join("out/stray.bin"), b"no", Some(&own))), Err(SaveError::Link));
    /// A drawing came from a flat file when its file is XML and the drawing was read as an OpenDocument one: the bytes decide, and not the name; neither does a file of
}
