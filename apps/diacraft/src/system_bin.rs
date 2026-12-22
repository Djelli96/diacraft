//! The window's system bin on the desktop: where **Delete file** on a recent drawing's row moves the file.
//!
//! The move is the `trash` crate's, which calls each platform's own bin: the shell's file operation with undo on Windows (the Recycle Bin), the file manager's call on
//! macOS (the Trash), and the freedesktop trash rules on Linux (the home trash, or the trash of the drive the file is on). Those calls are the crate's, and stay out of
//! this program's code, which has no `unsafe`.
//!
//! **What the owner chose** (2026-11-29): "Standard set + Delete file", described as "Also delete the file itself, with a confirmation, moving it to the system bin."
//! **And ruled** (2026-12-03): "Warn, then allow permanent delete": where the bin cannot take the file, the window says that it will be deleted permanently and asks
//! again, and only a second yes deletes it. For the Windows cases the check below cannot see, the owner ruled a **safety copy**.
//!
//! **The adapter turns every error of the crate, and a panic, into a refusal in words**, and an error never leads to the second question: it may be a permission or a busy
//! file, which the crate does not tell apart from a missing bin. Only the check made before anything is moved leads there. What the window checks before it asks (the file
//! is there, it is no folder) is checked again here, just before the move or the delete.
//!
//! * **macOS:** the crate's default, which this adapter keeps, asks Finder to delete the file with an AppleScript (`DeleteMethod::Finder`), not the `NSFileManager` call.
//!   **What Finder does on a volume with no Trash, or on a network share (delete at once, ask, or fail), is not known**, and nothing here can tell such a volume: there is no
//!   check and no offer. **No safety copy** either: the crate cannot list the Mac's Trash, so a copy could not be checked against it.
//! * **Linux:** the freedesktop trash rules. The crate takes a file from its folder only once the file is in a trash (that of its drive, or the home trash by a copy), and
//!   fails otherwise: there is no check, no offer and no safety copy, and a failure is a refusal.
//! * **Windows: the crate cannot be left to refuse.** It asks the shell to warn before it would delete a file outright, and it runs with no window of its own. Measured on
//!   Windows with the crate's version 5.4.0 (2026-12-03): a file named by its local path (`C:\...`) went to the Recycle Bin, and files of the same folder named by the
//!   drive's administrative share, as `\\localhost\C$\...` and as `\\?\UNC\localhost\C$\...`, were **deleted for good** while the crate answered that all was well. So on
//!   Windows the adapter looks first (`no_recycle_bin`), and **a file whose drive cannot be shown to have a Recycle Bin is not given to the crate**: the window asks the
//!   second question, and on its yes the adapter looks again and deletes the file with `std::fs::remove_file` (a link and not what it leads to; never a folder).
//!   - **No Recycle Bin is shown for** a network path (`\\server\share`, `\\?\UNC\...`), as chosen or once its folder is made whole by `std::fs::canonicalize` (which is how
//!     a mapped network drive shows its share); a device or volume path (`\\.\...`, `\\?\Volume{...}`), or anything else that does not lead to a drive letter; a drive whose
//!     root holds no `$Recycle.Bin` folder (a removable drive often has none, and a drive nothing was ever deleted from may have none yet); a folder on the way that is a
//!     link still, once made whole, or that cannot be read (a volume mounted in a folder); and a path of 260 characters or more.
//!   - **Refused, with no second question:** a folder that cannot be made whole, and the top of a drive.
//!   - **The current user's settings for the drive's Recycle Bin**, read last, once the file has passed every look above. The values read, each a
//!     `DWORD`: `NoRecycleFiles` under `Software\Microsoft\Windows\CurrentVersion\Policies\Explorer`, in `HKEY_CURRENT_USER` and in `HKEY_LOCAL_MACHINE` (1: a policy
//!     turns the bin off); and under `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume\{GUID}`, the subkey of the file's volume,
//!     `NukeOnDelete` (not 0: files are removed at once) and `MaxCapacity` (the most the bin holds, in MB). The volume's subkey is the one whose `\\?\Volume{GUID}\`
//!     `std::fs::canonicalize` makes whole to the drive's root (`\\?\C:\`); at most 64 subkeys are looked at, and a name that is not a GUID in braces is never made into
//!     a path. **No Recycle Bin is shown** when the policy is 1, when `NukeOnDelete` is not 0, or when the file is larger than `MaxCapacity` MB less 64 KB: the window
//!     asks the second question. **A value that is missing, or that cannot be read** (no subkey for the volume, a key that cannot be opened), **says nothing**, and
//!     today's flow follows: the safety copy, then the move. The registry is read with the `windows-registry` crate's safe calls.
//!   - **Assumptions of that check, none measured on Windows** (no public source on the layout was read; the Windows tester read `NukeOnDelete` and the limit in MB of
//!     C): the layout above; a MB of 1,048,576 bytes; that Windows makes room in a full bin by removing its oldest items, and destroys only a file
//!     larger than the whole limit, so the bin's present size (`SHQueryRecycleBinW`, which needs `unsafe`) is not read; 64 KB for what the bin's own record and the
//!     drive's clusters add; that `canonicalize` of a volume's GUID path gives its drive letter. Not read: the `RecycleBinSize` policy, and the system's defaults for a
//!     volume with no subkey (a bin left at its default size of a share of the drive).
//!   - **Given to the bin:** any other file whose whole path begins with a drive letter, on a drive whose root holds a `$Recycle.Bin` folder. A `subst` drive is judged by
//!     the drive it leads to.
//!   - **The safety copy**, for what the check cannot see: settings that could not be read (a bin turned off, or a file larger than the bin may hold, on a volume whose
//!     settings are not where the check looks), a removable drive that carries a `$Recycle.Bin` folder from elsewhere, and anything else not thought of (a third
//!     party's network file system that shows itself as a local drive).
//!   - **What a file larger than the bin may hold did** (measured on Windows, 2026-12-04, before the settings were read): a 21,135,488-byte drawing, on a C: whose bin
//!     was set to 16 MB, **stayed in its folder, not in the bin, with its copy kept and no words**: the crate's call did not answer. The crate asks the shell with
//!     `FOF_NO_UI | FOF_ALLOWUNDO | FOF_WANTNUKEWARNING` and gives it no owner window, and Microsoft's words for `FOF_WANTNUKEWARNING` are "Send a warning if a file or
//!     folder is being destroyed during a delete operation rather than recycled. This flag partially overrides FOF_NOCONFIRMATION." So for a file it would destroy,
//!     the shell asks a question of its own, and the call waits for the answer. The settings now keep such a file from the crate, and the window says when a move has
//!     not answered (`crates/ui-egui/src/system_bin.rs`). A yes to the shell's question would delete the file for good; the copy then stays and the person is asked. So before the move the adapter writes a copy of the
//!     file into `deleted-copies` in DiaCraft's folder for state (beside the list of recent drawings, never beside the drawing), named by the time, the file's name and
//!     eight hex digits of its folder, with a line in `index.txt` there that holds the file's full path; a line is added or taken out under a lock on `index.txt.lock`,
//!     since two windows may delete at once. **With no copy there is no move** (no room, no folder, a file that
//!     cannot be read, no folder of DiaCraft's own, as under `DIACRAFT_NO_PREFS`). After the move it looks in the Recycle Bin's list (the crate's `os_limited::list`):
//!     **found** is an item that was not listed before the move, deleted at or after it (two seconds of slack), with the file's name and its folder made whole, the case
//!     ignored. Found: the copy and its line are removed. Not found: the copy stays, and the window says where it is and asks whether to delete it. A move that fails with
//!     the file still in its folder removes the copy, since nothing was deleted. **A move that says all is well while something is at the path** (a sync client may have made
//!     a file there again at once) removes the copy only when a file there holds the copy's bytes; otherwise the bin's list decides, as above. A link is moved with no copy:
//!     what it leads to stays. **Nothing deletes a copy without the
//!     person's yes**: no limit of age or number, and the window tells of the copies left when it starts. The folder is not a cache the system clears.
//!   - **Not measured:** the check and the copy on Windows (that the bin's list gives the folder and name as they are compared here), and what `canonicalize` gives for a
//!     mapped network drive (the crate's own words say it gives the share's path).
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use diacraft_engine::shown;
use diacraft_ui_egui::system_bin::{SystemBin, Taken, not_movable, platform_bin_name};

/// The longest an error's own words are shown, in characters.
const SHOWN_ERROR: usize = 200;

#[cfg_attr(not(windows), allow(dead_code))] // Only Windows' check, and the tests, make one.
enum Verdict {
/// The folder of the safety copies, in DiaCraft's folder for state.
pub const COPIES_FOLDER: &str = "deleted-copies";

/// An item the Recycle Bin lists.
#[derive(Clone, Debug)]
#[cfg_attr(not(windows), allow(dead_code))] // Only Windows' listing, and the tests, make one.
struct Listed {
    id: OsString,
    name: OsString,
    /// The folder it was deleted from.
    folder: PathBuf,
    /// When it was deleted, in seconds since 1970.
    deleted: i64,
}

/// The items the bin holds now.
type Listing = Box<dyn Fn() -> Result<Vec<Listed>, String> + Send + Sync>;

/// What keeps a copy of a file while the Recycle Bin takes it, and looks for the file there afterwards.
#[cfg_attr(not(windows), allow(dead_code))] // Only Windows has one, and the tests.
struct SafetyNet {
    /// The folder of the copies; `None`: DiaCraft has no folder of its own.
    folder: Option<PathBuf>,
    listing: Listing,
    /// How many times the index's lock is tried for: [`LOCK_TRIES`].
    lock_tries: u32,
    net: Option<SafetyNet>,
}

impl DesktopBin {
    /// The bin of this machine. On Windows `copies` is the folder its safety copies go to ([`COPIES_FOLDER`] in DiaCraft's folder for state), and with `None` no copy
    fn with_safety_net(mut self, folder: Option<PathBuf>, listing: Listing) -> DesktopBin {
    fn checked_by(mut self, check: Check) -> DesktopBin {
/// An error of the file system, as words a refusal can hold.
fn reason(e: &std::io::Error) -> String {
    shown(e.to_string().trim_end_matches('.'), SHOWN_ERROR)
}

    fn listed(&self) -> Option<Vec<Listed>> {
    fn keep(&self, path: &Path) -> Result<PathBuf, String> {
    fn forget(&self, copy: &Path) {
    fn shows(&self, name: &OsStr, folder: &Path, before: &HashSet<OsString>, since: i64) -> bool {
    fn delete(&self, copy: &Path) -> Result<(), String> {
    fn kept(&self) -> Option<(usize, PathBuf)> {
fn no_recycle_bin(
#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;

    const BYTES: &[u8] = b"the person's drawing";

    fn scratch(what: &str) -> PathBuf {
    fn failing(error: fn() -> trash::Error, calls: Arc<AtomicUsize>) -> DesktopBin {
        let said = failing(|| trash::Error::Os { code: 1, description: "the drive has no Recycle Bin.".to_owned() }, calls)
            .take(&file, &|_| {})
            .unwrap_err();
    /// A bin whose check answers `verdict` for every path, and whose mover counts its calls and moves nothing.
    fn checked(verdict: Option<Verdict>, calls: Arc<AtomicUsize>) -> DesktopBin {
    /// What the test's bin lists.
    #[derive(Clone, Default)]
    struct Shelf(Arc<Mutex<Vec<Listed>>>);

    impl Shelf {
        fn listing(&self) -> Listing {
        fn put(&self, id: &str, file: &Path, deleted: i64) {
    fn now() -> i64 {
    fn netted(copies: Option<PathBuf>, shelf: &Shelf, moves: impl Fn(&Path) + Send + Sync + 'static) -> DesktopBin {
    fn copies_in(folder: &Path) -> Vec<PathBuf> {
    fn index_of(folder: &Path) -> String {
    fn drawing(what: &str) -> (PathBuf, PathBuf, PathBuf) {
    /// macOS and Linux have no check of their own: their bins are asked as before.
    /// The probe's three paths, as they were measured on Windows (2026-12-03): the local path went to the Recycle Bin, and the other two were deleted for good.
    const PROBE_SHARE: &str = r"\\localhost\C$\Users\carlo\trash-probe-files\b.txt";
    const PROBE_EXTENDED: &str = r"\\?\UNC\localhost\C$\Users\carlo\trash-probe-files\c.txt";
    const PROBE_LOCAL: &str = r"C:\Users\carlo\trash-probe-files\a.txt";
    const PROBE_LOCAL_WHOLE: &str = r"\\?\C:\Users\carlo\trash-probe-files\a.txt";

    fn judged(chosen: &str, whole: &str, bins: &[&str], mounts: &[&str]) -> Option<Verdict> {
    fn offered(verdict: Option<Verdict>) -> String {
    #[test]
}
