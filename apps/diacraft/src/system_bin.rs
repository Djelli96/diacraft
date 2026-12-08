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

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::fs::{File, TryLockError};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use diacraft_engine::shown;
use diacraft_ui_egui::system_bin::{SystemBin, Taken, not_movable, platform_bin_name};

/// The longest an error's own words are shown, in characters.
const SHOWN_ERROR: usize = 200;

/// What moves a file to the bin: the crate's call, or a test's.
type Mover = Box<dyn Fn(&Path) -> Result<(), trash::Error> + Send + Sync>;

/// What the check says of a file the bin must not be asked to take.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))] // Only Windows' check, and the tests, make one.
enum Verdict {
    /// The bin cannot be shown to take it: why. The person may delete it permanently, after they have said so a second time.
    NoBin(String),
    /// It cannot be reached, or its path is no file's: it is refused, and no permanent delete is offered.
    Refused(String),
}

/// A look at a path before the mover is asked: why it must not be asked, or `None` when it may be.
type Check = Box<dyn Fn(&Path) -> Option<Verdict> + Send + Sync>;

/// The folder of the safety copies, in DiaCraft's folder for state.
pub const COPIES_FOLDER: &str = "deleted-copies";

/// The file of the folder of copies that says where each came from: a line for each, with the time, the file's full path and the copy's name, between tabs.
const INDEX: &str = "index.txt";

/// The index being written anew.
const INDEX_NEW: &str = "index.txt.new";

/// What is locked while a line of the index is added or taken out, so that two windows that delete at once do not write over each other's lines.
const INDEX_LOCK: &str = "index.txt.lock";

/// How many times the index's lock is tried for before a window does without it: a second in all, with [`LOCK_WAIT`] between two tries.
#[cfg(any(windows, test))] // Only Windows has a safety net, and the tests.
const LOCK_TRIES: u32 = 100;

/// How long is waited between two tries for the index's lock.
const LOCK_WAIT: Duration = Duration::from_millis(10);

/// The most bytes of the index that are read to take a line out of it: a longer one is left as it is.
const MOST_INDEX_BYTES: u64 = 4 << 20;

/// The most copies counted at the start.
const MOST_COUNTED: usize = 10_000;

/// The longest name of a copy, in characters.
const LONGEST_COPY_NAME: usize = 119;

/// How many bytes of a file and of its copy are compared at a time.
const COMPARED_AT_ONCE: usize = 64 << 10;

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
}

/// Another program held the index's lock through every try.
struct Busy;

/// The lock on the index in `folder`, held until the answer is dropped (closing the file lets go of it): `None` where it cannot be had at all (the file cannot be made,
/// the file system has no locks), and [`Busy`] where another holds it still after `tries` tries.
fn lock_index(folder: &Path, tries: u32) -> Result<Option<File>, Busy> {
    let Ok(file) = File::options().create(true).truncate(false).write(true).open(folder.join(INDEX_LOCK)) else { return Ok(None) };
    for _ in 0..tries {
        match file.try_lock() {
            Ok(()) => return Ok(Some(file)),
            Err(TryLockError::WouldBlock) => std::thread::sleep(LOCK_WAIT),
            Err(TryLockError::Error(_)) => return Ok(None),
        }
    }
    Err(Busy)
}

/// The platform's bin.
pub struct DesktopBin {
    name: &'static str,
    mover: Mover,
    check: Check,
    net: Option<SafetyNet>,
}

impl DesktopBin {
    /// The bin of this machine. On Windows `copies` is the folder its safety copies go to ([`COPIES_FOLDER`] in DiaCraft's folder for state), and with `None` no copy
    /// can be made, so nothing is moved to the Recycle Bin; elsewhere no copy is made.
    pub fn system(copies: Option<PathBuf>) -> DesktopBin {
        let bin = DesktopBin::with_mover(platform_bin_name(), Box::new(|path| trash::delete(path))).checked_by(Box::new(platform_check));
        with_platform_net(bin, copies)
    }

    /// A bin named `name` whose moves are `mover`'s: for the tests of what the adapter makes of an answer. It has no check of its own and keeps no copy.
    pub fn with_mover(name: &'static str, mover: Mover) -> DesktopBin {
        DesktopBin { name, mover, check: Box::new(|_| None), net: None }
    }

    /// This bin, which keeps a copy of a file in `folder` while it is moved, and looks for it in `listing` afterwards.
    #[cfg(any(windows, test))]
    fn with_safety_net(mut self, folder: Option<PathBuf>, listing: Listing) -> DesktopBin {
        self.net = Some(SafetyNet { folder, listing, lock_tries: LOCK_TRIES });
        self
    }

    /// This bin, which looks at a path with `check` before its mover is asked.
    fn checked_by(mut self, check: Check) -> DesktopBin {
        self.check = check;
        self
    }

    /// Asks the mover to take the file at `path`; an error of its, or a panic, in words.
    fn move_it(&self, path: &Path) -> Result<(), String> {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.mover)(path))) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(words(&e, self.name)),
            Err(_) => Err(format!("the {} stopped with an internal error, and the file was left where it is", self.name)),
        }
    }
}

#[cfg(windows)]
fn with_platform_net(bin: DesktopBin, copies: Option<PathBuf>) -> DesktopBin {
    bin.with_safety_net(copies, Box::new(recycle_bin_listing))
}

#[cfg(not(windows))]
fn with_platform_net(bin: DesktopBin, _copies: Option<PathBuf>) -> DesktopBin {
    bin
}

/// The Recycle Bin's items, as the crate lists them.
#[cfg(windows)]
fn recycle_bin_listing() -> Result<Vec<Listed>, String> {
    let items = trash::os_limited::list().map_err(|e| e.to_string())?;
    Ok(items.into_iter().map(|item| Listed { id: item.id, name: item.name, folder: item.original_parent, deleted: item.time_deleted }).collect())
}

/// An error of the file system, as words a refusal can hold.
fn reason(e: &std::io::Error) -> String {
    shown(e.to_string().trim_end_matches('.'), SHOWN_ERROR)
}

/// A path on one line of the index.
fn one_line(path: &Path) -> String {
    path.to_string_lossy().chars().map(|c| if c.is_control() { '?' } else { c }).collect()
}

impl SafetyNet {
    /// What the bin holds now, or `None` when it cannot be listed.
    fn listed(&self) -> Option<Vec<Listed>> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.listing)())).ok()?.ok()
    }

    /// Copies the file at `path` into the folder of copies under a name of its own, and adds its line to the index. What fails leaves no copy.
    fn keep(&self, path: &Path) -> Result<PathBuf, String> {
        let folder = self.folder.as_deref().ok_or_else(|| "DiaCraft has no folder of its own to keep one in".to_owned())?;
        std::fs::create_dir_all(folder).map_err(|e| reason(&e))?;
        let file = path.file_name().ok_or_else(|| "its name could not be read".to_owned())?.to_string_lossy();
        let from = path.parent().map(Path::to_string_lossy).unwrap_or_default();
        let stamp = jiff::Timestamp::now().strftime("%Y%m%dT%H%M%SZ").to_string();
        let mut made = None;
        for n in 1..=100 {
            let copy = folder.join(copy_name(&stamp, &file, &from, n));
            match File::options().write(true).create_new(true).open(&copy) {
                Ok(out) => {
                    made = Some((copy, out));
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(reason(&e)),
            }
        }
        let (copy, mut out) = made.ok_or_else(|| "too many copies of it were made at once".to_owned())?;
        // The bytes are written anew, not with the system's copy, which would give a read-only file's copy its mark and leave it impossible to flush.
        let written = (|| -> std::io::Result<()> {
            let mut source = File::open(path)?;
            let copied = std::io::copy(&mut source, &mut out)?;
            out.sync_all()?;
            if copied != source.metadata()?.len() {
                return Err(std::io::Error::other("the copy is not the size of the file"));
            }
            // The line is added even when the lock is not had: it is what says where the copy came from.
            let _lock = lock_index(folder, self.lock_tries);
            let mut index = File::options().append(true).create(true).open(folder.join(INDEX))?;
            writeln!(index, "{stamp}\t{}\t{}", one_line(path), copy.file_name().unwrap_or_default().to_string_lossy())?;
            index.sync_all()
        })();
        match written {
            Ok(()) => Ok(copy),
            Err(e) => {
                // A copy that did not come out whole is no copy: the file is still in its folder.
                std::fs::remove_file(&copy).ok();
                Err(reason(&e))
            }
        }
    }

    /// Takes the line of `copy` out of the index. A line that stays says where a copy that is gone came from, which does no harm: it stays when another window holds the
    /// index's lock through every try.
    fn unlist(&self, copy: &Path) {
        self.unlist_with(copy, || {});
    }

    /// [`SafetyNet::unlist`], running `between` once the index has been read and before it is written anew: where a test lets another window add a line.
    fn unlist_with(&self, copy: &Path, between: impl FnOnce()) {
        let (Some(folder), Some(name)) = (self.folder.as_deref(), copy.file_name()) else { return };
        // Held from the read to the rename: a line another window adds in between would be lost.
        let Ok(_lock) = lock_index(folder, self.lock_tries) else { return };
        let index = folder.join(INDEX);
        if !std::fs::metadata(&index).is_ok_and(|found| found.len() <= MOST_INDEX_BYTES) {
            return;
        }
        let Ok(text) = std::fs::read_to_string(&index) else { return };
        let name = name.to_string_lossy();
        let rest: String = text.lines().filter(|line| line.rsplit('\t').next() != Some(&*name)).flat_map(|line| [line, "\n"]).collect();
        between();
        if rest.is_empty() {
            std::fs::remove_file(&index).ok();
            return;
        }
        let new = folder.join(INDEX_NEW);
        if std::fs::write(&new, rest).is_ok() {
            std::fs::rename(&new, &index).ok();
        }
    }

    /// Removes a copy that is no longer needed: the file is in the bin, or was never moved. A copy that cannot be removed stays, and the next start tells of it.
    fn forget(&self, copy: &Path) {
        if std::fs::remove_file(copy).is_ok() {
            self.unlist(copy);
        }
    }

    /// Whether the bin now shows the file `name` of the folder `folder`: an item that was not in it before the move (`before`), deleted at or after `since`.
    fn shows(&self, name: &OsStr, folder: &Path, before: &HashSet<OsString>, since: i64) -> bool {
        let Some(items) = self.listed() else { return false };
        // The bin keeps whole seconds, and a clock's two readings may stand on either side of one.
        items.iter().any(|item| {
            !before.contains(&item.id) && item.deleted >= since.saturating_sub(2) && same_name(&item.name, name) && same_folder(&item.folder, folder)
        })
    }

    /// Deletes a copy for good, when the person said so: only a file of the folder of copies.
    fn delete(&self, copy: &Path) -> Result<(), String> {
        let ours = self.folder.as_deref().is_some_and(|folder| copy.parent() == Some(folder))
            && copy.file_name().is_some_and(|name| !is_index_file(name))
            && std::fs::symlink_metadata(copy).is_ok_and(|found| found.is_file());
        if !ours {
            return Err("it is not one of DiaCraft's copies".to_owned());
        }
        std::fs::remove_file(copy).map_err(|e| reason(&e))?;
        self.unlist(copy);
        Ok(())
    }

    /// How many copies the folder holds, and the folder; `None` when it holds none.
    fn kept(&self) -> Option<(usize, PathBuf)> {
        let folder = self.folder.as_deref()?;
        let count = std::fs::read_dir(folder)
            .ok()?
            .take(MOST_COUNTED)
            .flatten()
            .filter(|entry| !is_index_file(&entry.file_name()) && entry.file_type().is_ok_and(|kind| kind.is_file()))
            .count();
        (count > 0).then(|| (count, folder.to_path_buf()))
    }
}

/// Whether `name`, of a file in the folder of copies, is one of the index's files and not a copy.
fn is_index_file(name: &OsStr) -> bool {
    name == INDEX || name == INDEX_NEW || name == INDEX_LOCK
}

/// Whether `path` is a plain file, not a link, that holds the bytes of `copy`. What cannot be read is not shown to hold them.
fn holds_the_bytes_of(path: &Path, copy: &Path) -> bool {
    let length = |at: &Path| std::fs::symlink_metadata(at).ok().filter(std::fs::Metadata::is_file).map(|found| found.len());
    let (Some(there), Some(kept)) = (length(path), length(copy)) else { return false };
    there == kept && same_start(path, copy, kept).unwrap_or(false)
}

/// Whether the first `length` bytes of the two files are the same, read a piece at a time.
fn same_start(a: &Path, b: &Path, length: u64) -> std::io::Result<bool> {
    let (mut a, mut b) = (File::open(a)?, File::open(b)?);
    let (mut of_a, mut of_b) = (vec![0_u8; COMPARED_AT_ONCE], vec![0_u8; COMPARED_AT_ONCE]);
    let mut left = length;
    while left > 0 {
        let take = usize::try_from(left).unwrap_or(COMPARED_AT_ONCE).min(COMPARED_AT_ONCE);
        let (Some(of_a), Some(of_b)) = (of_a.get_mut(..take), of_b.get_mut(..take)) else { return Ok(false) };
        a.read_exact(of_a)?;
        b.read_exact(of_b)?;
        if of_a != of_b {
            return Ok(false);
        }
        left = left.saturating_sub(take as u64);
    }
    Ok(true)
}

/// Whether two names are one file's, as Windows reads them: with the case ignored.
fn same_name(a: &OsStr, b: &OsStr) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

/// Whether the folder the bin gives for an item is the folder the file was in: the bin writes it as the shell is given it, and the whole path of `canonicalize` begins with
/// `\\?\`.
fn same_folder(listed: &Path, folder: &Path) -> bool {
    let plain = |path: &Path| {
        let text = path.to_string_lossy().replace('/', r"\");
        text.strip_prefix(r"\\?\").unwrap_or(&text).trim_end_matches('\\').to_lowercase()
    };
    plain(listed) == plain(folder)
}

/// The name of a copy of the file `file` of the folder `folder`, made at `stamp`: when, the file's name and eight hex digits of its folder, in under 120 characters, with
/// the file's type kept so that the copy opens. `n` tells copies of one second apart.
fn copy_name(stamp: &str, file: &str, folder: &str, n: u32) -> String {
    let clean: String = file.chars().filter(|c| !c.is_control()).collect();
    let (stem, kind) = match clean.rsplit_once('.') {
        Some((stem, kind)) if !stem.is_empty() && kind.chars().count() < 20 => (stem, format!(".{kind}")),
        _ => (clean.as_str(), String::new()),
    };
    let again = if n > 1 { format!("-{n}") } else { String::new() };
    // FNV-1a, 32 bits: the same folder gives the same digits in every build.
    let hash = folder.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    // The stamp, two `_`, eight digits, the number and the type take their room first.
    let fixed = stamp.chars().count().saturating_add(10).saturating_add(again.len()).saturating_add(kind.chars().count());
    let stem: String = stem.chars().take(LONGEST_COPY_NAME.saturating_sub(fixed)).collect();
    format!("{stamp}_{stem}_{hash:08x}{again}{kind}")
}

/// What Windows says of a file its bin must not be asked to take, or `None` when it may be asked. Only Windows has a check of its own (the module's words say why): here it
/// asks the file system what [`no_recycle_bin`] decides from.
#[cfg(windows)]
fn platform_check(path: &Path) -> Option<Verdict> {
    no_recycle_bin(
        &path.to_string_lossy(),
        || {
            // The folder is made whole and the file's name is kept, as the crate does it before it asks the shell: a link moves from the folder it is in.
            let folder = std::fs::canonicalize(path.parent()?).ok()?;
            Some(folder.join(path.file_name()?).to_string_lossy().into_owned())
        },
        |root| std::fs::symlink_metadata(format!("{root}$Recycle.Bin")).is_ok_and(|found| found.is_dir()),
        // A volume mounted in a folder is what `canonicalize` leaves as a link.
        |folder| std::fs::symlink_metadata(folder).is_ok_and(|found| !found.file_type().is_symlink()),
        |letter| recycle_bin_settings(letter, path),
    )
}

/// Where the current user's settings of each volume's Recycle Bin are, under `HKEY_CURRENT_USER`: a subkey for each volume, named by its GUID in braces.
#[cfg(windows)]
const BIN_VOLUMES: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume"; // brand-ok: a registry path the system defines

/// Where the policy that turns the Recycle Bin off is (`NoRecycleFiles`), under `HKEY_CURRENT_USER` and `HKEY_LOCAL_MACHINE`.
#[cfg(windows)]
const EXPLORER_POLICIES: &str = r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer"; // brand-ok: a registry path the system defines

/// Why the settings of drive `letter`'s Recycle Bin say that it will not take the file at `path` ([`over_the_settings`]), read from the registry; `None` when they do not
/// say so, or cannot be read.
#[cfg(windows)]
fn recycle_bin_settings(letter: char, path: &Path) -> Option<String> {
    use windows_registry::{CURRENT_USER, LOCAL_MACHINE};
    let policy_off = [CURRENT_USER, LOCAL_MACHINE]
        .into_iter()
        .any(|hive| hive.open(EXPLORER_POLICIES).and_then(|key| key.get_u32("NoRecycleFiles")).is_ok_and(|value| value == 1));
    // A size that cannot be read is no size: only the policy and `NukeOnDelete` then decide.
    let len = std::fs::symlink_metadata(path).map_or(0, |found| found.len());
    let settings = CURRENT_USER.open(BIN_VOLUMES).ok().and_then(|volumes| {
        let name = volume_of_drive(letter, volumes.keys().ok()?, |volume| {
            std::fs::canonicalize(volume).ok().map(|root| root.to_string_lossy().into_owned())
        })?;
        let volume = volumes.open(&name).ok()?;
        Some(BinSettings { nuke: volume.get_u32("NukeOnDelete").ok(), capacity_mb: volume.get_u32("MaxCapacity").ok() })
    });
    over_the_settings(letter, len, policy_off, settings)
}

#[cfg(not(windows))]
fn platform_check(_path: &Path) -> Option<Verdict> {
    None
}

/// The longest path the check lets through, in UTF-16 units and written as the shell is given it (`C:\...`): Windows' old limit of 260, less the end of the text.
#[cfg(any(windows, test))]
const LONGEST_PATH: usize = 259;

#[cfg(any(windows, test))]
const ON_A_NETWORK: &str = "it is on a network path";

#[cfg(any(windows, test))]
const ON_NO_DRIVE: &str = "its path does not lead to a drive letter";

/// The drive letter a path begins with, and what follows the `\` after it: `C:\a\b` gives `C` and `a\b`.
#[cfg(any(windows, test))]
fn drive_of(path: &str) -> Option<(char, &str)> {
    let mut chars = path.chars();
    let letter = chars.next().filter(char::is_ascii_alphabetic)?;
    Some((letter, chars.as_str().strip_prefix(r":\")?))
}

/// Why the bin cannot be shown to take a path whose text begins like a share's or a device's, or `None` for any other text. A forward slash counts as a backslash, as
/// Windows reads it.
#[cfg(any(windows, test))]
fn share_or_device(path: &str) -> Option<&'static str> {
    let path = path.replace('/', r"\");
    let after = path.strip_prefix(r"\\")?;
    match after.strip_prefix(r"?\") {
        // `\\?\C:\...` is a drive's path written whole.
        Some(rest) if drive_of(rest).is_some() => None,
        Some(rest) if rest.get(..4).is_some_and(|start| start.eq_ignore_ascii_case(r"UNC\")) => Some(ON_A_NETWORK),
        Some(_) => Some(ON_NO_DRIVE),
        None if after.starts_with(r".\") => Some(ON_NO_DRIVE),
        None => Some(ON_A_NETWORK),
    }
}

/// A megabyte as the Recycle Bin's settings count it.
#[cfg(any(windows, test))]
const MB: u64 = 1 << 20;

/// What a file may lack of the bin's whole limit and still be too large for it.
#[cfg(any(windows, test))]
const LIMIT_SLACK: u64 = 64 << 10;

/// The most volume subkeys of the settings that are looked at.
#[cfg(any(windows, test))]
const MOST_VOLUMES: usize = 64;

/// What the current user's settings say of one volume's Recycle Bin, as far as they could be read.
#[cfg(any(windows, test))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct BinSettings {
    /// `NukeOnDelete`: not 0 when files are removed at once and not recycled.
    nuke: Option<u32>,
    /// `MaxCapacity`: the most the bin holds, in MB.
    capacity_mb: Option<u32>,
}

/// Why the settings say that the Recycle Bin of drive `letter` will not take a file of `len` bytes, as words that follow "It cannot be moved because "; `None` when they
/// do not say so, or nothing could be read. `policy_off`: a policy turns the bin off. A file within the limit is taken: the bin makes room for it.
#[cfg(any(windows, test))]
fn over_the_settings(letter: char, len: u64, policy_off: bool, settings: Option<BinSettings>) -> Option<String> {
    if policy_off {
        return Some("a policy of this computer turns the Recycle Bin off".to_owned());
    }
    let settings = settings?;
    let drive = letter.to_ascii_uppercase();
    if settings.nuke.is_some_and(|nuke| nuke != 0) {
        return Some(format!("the Recycle Bin of drive {drive}: is set to remove files at once"));
    }
    let capacity = settings.capacity_mb?;
    let limit = u64::from(capacity).saturating_mul(MB);
    (len > limit.saturating_sub(LIMIT_SLACK)).then(|| format!("it is larger than the {capacity} MB the Recycle Bin of drive {drive}: may hold"))
}

/// The name of the volume subkey (`{GUID}`) among `names` whose volume is drive `letter`: the first whose `\\?\Volume{GUID}\` `root_of` makes whole to `\\?\X:\`. Only
/// [`MOST_VOLUMES`] names are looked at, and a name that is not a GUID in braces is passed over.
#[cfg(any(windows, test))]
fn volume_of_drive(letter: char, names: impl IntoIterator<Item = String>, root_of: impl Fn(&str) -> Option<String>) -> Option<String> {
    let drive = format!(r"\\?\{}:\", letter.to_ascii_uppercase());
    names
        .into_iter()
        .take(MOST_VOLUMES)
        .filter(|name| is_volume_name(name))
        .find(|name| root_of(&format!(r"\\?\Volume{name}\")).is_some_and(|root| root.eq_ignore_ascii_case(&drive)))
}

/// Whether `name` is a GUID in braces, `{01234567-89ab-cdef-0123-456789abcdef}`, and nothing else.
#[cfg(any(windows, test))]
fn is_volume_name(name: &str) -> bool {
    let Some(inner) = name.strip_prefix('{').and_then(|rest| rest.strip_suffix('}')) else { return false };
    let groups: Vec<&str> = inner.split('-').collect();
    groups.len() == 5
        && groups.iter().zip([8, 4, 4, 4, 12]).all(|(group, len)| group.len() == len && group.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

/// Whether Windows' Recycle Bin may be asked to take a file: `None` when it may, else why not. It decides, and moves and deletes nothing. The words of a verdict follow
/// "It cannot be moved because " (no full stop at the end).
///
/// `chosen` is the file's path as it was chosen. `whole` makes it whole, with its folder as `std::fs::canonicalize` gives it (`\\?\C:\...`): it is not called for a path
/// that names a share or a device, so nothing on a network is looked at. `root_holds_bin` says whether a drive's root (`C:\`) holds a `$Recycle.Bin` folder, and
/// `plain_folder` whether a folder on the way (`\\?\C:\a`) is one that can be read and leads to no other volume. Whatever cannot be shown to have a bin has none.
/// `limits`, asked last with the drive's letter (upper case), says why the current user's settings for that drive's bin will not take the file, if they do.
#[cfg(any(windows, test))]
fn no_recycle_bin(
    chosen: &str,
    whole: impl FnOnce() -> Option<String>,
    root_holds_bin: impl FnOnce(&str) -> bool,
    plain_folder: impl Fn(&str) -> bool,
    limits: impl FnOnce(char) -> Option<String>,
) -> Option<Verdict> {
    let no_bin = |why: &str| Some(Verdict::NoBin(why.to_owned()));
    if let Some(why) = share_or_device(chosen) {
        return no_bin(why);
    }
    let Some(whole) = whole() else { return Some(Verdict::Refused("its folder could not be reached".to_owned())) };
    if let Some(why) = share_or_device(&whole) {
        return no_bin(why);
    }
    let Some((letter, rest)) = whole.strip_prefix(r"\\?\").and_then(drive_of) else { return no_bin(ON_NO_DRIVE) };
    if rest.is_empty() {
        return Some(Verdict::Refused("it is the top of a drive".to_owned()));
    }
    // The shell is given `C:\` and what follows it: a letter, a colon and a backslash are three units.
    if rest.encode_utf16().count().saturating_add(3) > LONGEST_PATH {
        return no_bin(&format!("its path is longer than {LONGEST_PATH} characters"));
    }
    if !root_holds_bin(&format!(r"{letter}:\")) {
        return no_bin(&format!("no Recycle Bin was found on drive {}:", letter.to_ascii_uppercase()));
    }
    // The root was asked about the drive: a folder on the way that leads elsewhere is another volume's, about which nothing is known.
    let start = whole.len().saturating_sub(rest.len());
    for (at, _) in rest.match_indices('\\') {
        if !whole.get(..start.saturating_add(at)).is_some_and(&plain_folder) {
            return no_bin("a folder in its path leads to another volume");
        }
    }
    // Last, what the current user's settings say of this drive's bin.
    if let Some(why) = limits(letter.to_ascii_uppercase()) {
        return no_bin(&why);
    }
    None
}

/// Why `path` is nothing to act on at all, whichever the bin: it is not whole, it is gone, or what is at it is no file.
fn unfit(path: &Path) -> Option<String> {
    // The crate makes a relative path whole from the folder the program runs in: a path that is not whole is never the file the person chose.
    if !path.is_absolute() {
        return Some("its path is not a full path".to_owned());
    }
    not_movable(path)
}

impl SystemBin for DesktopBin {
    fn name(&self) -> &str {
        self.name
    }

    fn cannot_take(&self, path: &Path) -> Option<String> {
        // What is nothing to act on is `take`'s to refuse, and is never offered for a permanent delete.
        if unfit(path).is_some() {
            return None;
        }
        match (self.check)(path)? {
            Verdict::NoBin(why) => Some(why),
            Verdict::Refused(_) => None,
        }
    }

    fn take(&self, path: &Path, copied: &dyn Fn(&Path)) -> Result<Taken, String> {
        if let Some(reason) = unfit(path) {
            return Err(reason);
        }
        // Whether this file may be given to the bin at all, decided before the mover is asked, whoever calls.
        match (self.check)(path) {
            Some(Verdict::NoBin(why)) => return Err(format!("it cannot be moved to the {}: {why}", self.name)),
            Some(Verdict::Refused(reason)) => return Err(reason),
            None => {}
        }
        // A link is moved with no copy: what it leads to stays.
        let link = std::fs::symlink_metadata(path).is_ok_and(|found| found.file_type().is_symlink());
        let Some(net) = self.net.as_ref().filter(|_| !link) else { return self.move_it(path).map(|()| Taken::InBin) };
        // No copy, no move.
        let copy = net.keep(path).map_err(|why| format!("no safety copy could be made: {why}"))?;
        copied(&copy);
        // What the bin holds before the move, so that an older drawing of the same name is not taken for this one.
        let before: Option<HashSet<OsString>> = net.listed().map(|items| items.into_iter().map(|item| item.id).collect());
        let folder = path.parent().and_then(|folder| std::fs::canonicalize(folder).ok());
        let since = jiff::Timestamp::now().as_second();
        let moved = self.move_it(path);
        // A move that failed with something at the path deleted nothing. One that said all was well may have been followed by a program that made a file there again (a
        // sync client), so only the copy's own bytes there show that nothing is lost; otherwise the bin's list below decides what becomes of the copy.
        if std::fs::symlink_metadata(path).is_ok() && (moved.is_err() || holds_the_bytes_of(path, &copy)) {
            net.forget(&copy);
            return Err(moved.err().unwrap_or_else(|| format!("the {} did not take it: it is still in its folder", self.name)));
        }
        let found = moved.is_ok()
            && match (&before, &folder, path.file_name()) {
                (Some(before), Some(folder), Some(name)) => net.shows(name, folder, before, since),
                _ => false,
            };
        if found {
            net.forget(&copy);
            Ok(Taken::InBin)
        } else {
            Ok(Taken::NotShown { copy })
        }
    }

    fn delete_copy(&self, copy: &Path) -> Result<(), String> {
        self.net.as_ref().ok_or_else(|| "no copy is kept here".to_owned())?.delete(copy)
    }

    fn kept_copies(&self) -> Option<(usize, PathBuf)> {
        self.net.as_ref()?.kept()
    }

    /// Deletes one file, or one link and not what it leads to, with the standard library: only where the check says, now, that the bin cannot take it.
    fn delete_permanently(&self, path: &Path) -> Result<(), String> {
        if let Some(reason) = unfit(path) {
            return Err(reason);
        }
        match (self.check)(path) {
            Some(Verdict::NoBin(_)) => {
                std::fs::remove_file(path).map_err(|e| format!("it could not be deleted ({})", shown(&e.to_string(), SHOWN_ERROR)))
            }
            Some(Verdict::Refused(reason)) => Err(reason),
            None => Err(format!("the {} can take it now, so it was not deleted permanently", self.name)),
        }
    }
}

/// An error of the crate as words that follow "plan.vsdx was not deleted: ".
fn words(e: &trash::Error, bin: &str) -> String {
    match e {
        trash::Error::Os { description, .. } | trash::Error::Unknown { description } => {
            format!("the {bin} could not take it ({})", shown(description.trim().trim_end_matches('.'), SHOWN_ERROR))
        }
        trash::Error::CouldNotAccess { .. } => "it could not be reached".to_owned(),
        trash::Error::CanonicalizePath { .. } => "its folder could not be reached".to_owned(),
        trash::Error::TargetedRoot => "it is the top of a drive".to_owned(),
        trash::Error::ConvertOsString { .. } => "its name could not be read".to_owned(),
        #[cfg(all(unix, not(target_os = "macos"), not(target_os = "ios"), not(target_os = "android")))]
        trash::Error::FileSystem { source, .. } => format!("the {bin} could not take it ({})", shown(&source.to_string(), SHOWN_ERROR)),
        _ => format!("the {bin} could not take it"),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use super::*;

    const BYTES: &[u8] = b"the person's drawing";

    fn scratch(what: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("diacraft-desktop-bin-{what}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn failing(error: fn() -> trash::Error, calls: Arc<AtomicUsize>) -> DesktopBin {
        DesktopBin::with_mover(
            "Trash",
            Box::new(move |_| {
                calls.fetch_add(1, Ordering::SeqCst);
                Err(error())
            }),
        )
    }

    /// Every error of the crate is a refusal in words, and the file stays where it is with its bytes: the adapter has no way to delete it.
    #[test]
    fn every_error_of_the_bin_is_a_refusal_and_the_file_stays() {
        let dir = scratch("errors");
        let file = dir.join("plan.vsdx");
        std::fs::write(&file, BYTES).unwrap();
        let errors: [fn() -> trash::Error; 6] = [
            || trash::Error::Os { code: -2147024809, description: "the drive has no Recycle Bin".to_owned() },
            || trash::Error::Unknown { description: "Some operations were aborted".to_owned() },
            || trash::Error::CouldNotAccess { target: "x".to_owned() },
            || trash::Error::CanonicalizePath { original: PathBuf::from("/x") },
            || trash::Error::TargetedRoot,
            || trash::Error::ConvertOsString { original: std::ffi::OsString::from("x") },
        ];
        let calls = Arc::new(AtomicUsize::new(0));
        for error in errors {
            let said = failing(error, calls.clone()).take(&file, &|_| {}).unwrap_err();
            assert!(!said.is_empty() && !said.ends_with('.') && !said.contains("Error during"), "{said}");
            assert_eq!(std::fs::read(&file).unwrap(), BYTES, "{said}");
        }
        assert_eq!(calls.load(Ordering::SeqCst), 6);
        let said = failing(|| trash::Error::Os { code: 1, description: "the drive has no Recycle Bin.".to_owned() }, calls)
            .take(&file, &|_| {})
            .unwrap_err();
        assert_eq!(said, "the Trash could not take it (the drive has no Recycle Bin)");
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A bin that panics leaves the file, and says so.
    #[test]
    fn a_bin_that_panics_is_a_refusal() {
        let dir = scratch("panics");
        let file = dir.join("plan.vsdx");
        std::fs::write(&file, BYTES).unwrap();
        let bin = DesktopBin::with_mover("Recycle Bin", Box::new(|_| panic!("a bug in the bin")));
        let said = bin.take(&file, &|_| {}).unwrap_err();
        assert!(said.contains("Recycle Bin") && said.contains("left where it is"), "{said}");
        assert_eq!(std::fs::read(&file).unwrap(), BYTES);
        std::fs::remove_dir_all(&dir).ok();
    }

    /// The bin is not asked for a path that is not whole, a file that is gone, or a folder.
    #[test]
    fn what_is_no_file_never_reaches_the_bin() {
        let dir = scratch("checks");
        let folder = dir.join("folder.vsdx");
        std::fs::create_dir_all(&folder).unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = calls.clone();
        let bin = DesktopBin::with_mover(
            "Trash",
            Box::new(move |_| {
                counted.fetch_add(1, Ordering::SeqCst);
                Ok(())
            }),
        );
        assert_eq!(bin.take(Path::new("relative/plan.vsdx"), &|_| {}).unwrap_err(), "its path is not a full path");
        assert!(bin.take(&dir.join("gone.vsdx"), &|_| {}).unwrap_err().starts_with("it is no longer in "));
        assert!(bin.take(&folder, &|_| {}).unwrap_err().contains("folder"));
        assert!(folder.is_dir());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        std::fs::remove_dir_all(&dir).ok();
    }

    /// The bin of this machine has the platform's name. (It is never asked to move anything here: no test reaches the person's bin.)
    #[test]
    fn the_system_bin_has_the_platforms_name() {
        assert_eq!(DesktopBin::system(None).name(), platform_bin_name());
    }

    /// A bin whose check answers `verdict` for every path, and whose mover counts its calls and moves nothing.
    fn checked(verdict: Option<Verdict>, calls: Arc<AtomicUsize>) -> DesktopBin {
        DesktopBin::with_mover(
            "Recycle Bin",
            Box::new(move |_| {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(())
            }),
        )
        .checked_by(Box::new(move |_| verdict.clone()))
    }

    /// A drive with no bin: the mover is never asked, the window is told why (so that it asks about a permanent delete), and only that delete takes the file.
    #[test]
    fn a_file_the_bin_cannot_take_is_offered_and_never_given_to_the_mover() {
        let dir = scratch("offered");
        let file = dir.join("plan.vsdx");
        std::fs::write(&file, BYTES).unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let bin = checked(Some(Verdict::NoBin("no Recycle Bin was found on drive E:".to_owned())), calls.clone());
        assert_eq!(bin.cannot_take(&file).as_deref(), Some("no Recycle Bin was found on drive E:"));
        assert_eq!(bin.take(&file, &|_| {}).unwrap_err(), "it cannot be moved to the Recycle Bin: no Recycle Bin was found on drive E:");
        assert_eq!(std::fs::read(&file).unwrap(), BYTES, "looking and a move delete nothing");
        bin.delete_permanently(&file).unwrap();
        assert!(!file.exists());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        std::fs::remove_dir_all(&dir).ok();
    }

    /// Where the bin can take the file there is no permanent delete, whoever asks for one.
    #[test]
    fn a_file_the_bin_can_take_is_never_deleted_permanently() {
        let dir = scratch("takes");
        let file = dir.join("plan.vsdx");
        std::fs::write(&file, BYTES).unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let bin = checked(None, calls.clone());
        assert_eq!(bin.cannot_take(&file), None);
        let said = bin.delete_permanently(&file).unwrap_err();
        assert!(said.contains("Recycle Bin") && said.contains("not deleted permanently"), "{said}");
        assert_eq!(std::fs::read(&file).unwrap(), BYTES);
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A path the check cannot resolve is a plain refusal.
    #[test]
    fn what_cannot_be_reached_is_refused_and_never_offered() {
        let dir = scratch("unreached");
        let file = dir.join("plan.vsdx");
        std::fs::write(&file, BYTES).unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let bin = checked(Some(Verdict::Refused("its folder could not be reached".to_owned())), calls.clone());
        assert_eq!(bin.cannot_take(&file), None);
        assert_eq!(bin.take(&file, &|_| {}).unwrap_err(), "its folder could not be reached");
        assert_eq!(bin.delete_permanently(&file).unwrap_err(), "its folder could not be reached");
        assert_eq!(std::fs::read(&file).unwrap(), BYTES);
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A permanent delete takes one file or one link, never a folder, and a path that is not whole is nobody's.
    #[test]
    fn a_permanent_delete_takes_a_file_or_a_link_and_nothing_else() {
        let dir = scratch("narrow");
        let folder = dir.join("folder.vsdx");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("inside.vsdx"), BYTES).unwrap();
        let bin = checked(Some(Verdict::NoBin("it is on a network path".to_owned())), Arc::new(AtomicUsize::new(0)));
        assert_eq!(bin.delete_permanently(Path::new("relative/plan.vsdx")).unwrap_err(), "its path is not a full path");
        assert!(bin.delete_permanently(&dir.join("gone.vsdx")).unwrap_err().starts_with("it is no longer in "));
        assert!(bin.delete_permanently(&folder).unwrap_err().contains("folder"));
        assert_eq!(bin.cannot_take(&folder), None, "a folder is not offered");
        assert_eq!(std::fs::read(folder.join("inside.vsdx")).unwrap(), BYTES);
        #[cfg(unix)]
        {
            let link = dir.join("link.vsdx");
            std::os::unix::fs::symlink(folder.join("inside.vsdx"), &link).unwrap();
            bin.delete_permanently(&link).unwrap();
            assert!(std::fs::symlink_metadata(&link).is_err(), "the link is gone");
            assert_eq!(std::fs::read(folder.join("inside.vsdx")).unwrap(), BYTES, "what it led to stays");
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    /// What the test's bin lists.
    #[derive(Clone, Default)]
    struct Shelf(Arc<Mutex<Vec<Listed>>>);

    impl Shelf {
        fn listing(&self) -> Listing {
            let items = self.0.clone();
            Box::new(move || Ok(items.lock().unwrap().clone()))
        }

        /// Lists `file` as deleted at `deleted`, under `id`.
        fn put(&self, id: &str, file: &Path, deleted: i64) {
            let folder = std::fs::canonicalize(file.parent().unwrap()).unwrap();
            self.0.lock().unwrap().push(Listed { id: id.into(), name: file.file_name().unwrap().to_owned(), folder, deleted });
        }
    }

    fn now() -> i64 {
        jiff::Timestamp::now().as_second()
    }

    /// A bin with the safety net over `copies`, whose mover does `moves` and then answers Ok.
    fn netted(copies: Option<PathBuf>, shelf: &Shelf, moves: impl Fn(&Path) + Send + Sync + 'static) -> DesktopBin {
        DesktopBin::with_mover(
            "Recycle Bin",
            Box::new(move |path| {
                moves(path);
                Ok(())
            }),
        )
        .with_safety_net(copies, shelf.listing())
    }

    /// The copies in `folder`: every file but the index and its lock.
    fn copies_in(folder: &Path) -> Vec<PathBuf> {
        let Ok(read) = std::fs::read_dir(folder) else { return Vec::new() };
        read.map(|e| e.unwrap().path()).filter(|p| p.file_name().is_some_and(|n| n != "index.txt" && n != "index.txt.lock")).collect()
    }

    fn index_of(folder: &Path) -> String {
        std::fs::read_to_string(folder.join("index.txt")).unwrap_or_default()
    }

    /// A drawing in a folder of its own, and the folder the copies go to.
    fn drawing(what: &str) -> (PathBuf, PathBuf, PathBuf) {
        let dir = scratch(what);
        std::fs::remove_dir_all(&dir).ok();
        let work = dir.join("work");
        std::fs::create_dir_all(&work).unwrap();
        let file = work.join("plan.vsdx");
        std::fs::write(&file, BYTES).unwrap();
        (dir.clone(), file, dir.join("state").join("deleted-copies"))
    }

    /// The copy is there, with the file's bytes and a line of the index, before the file is moved; once the bin shows the file, the copy and its line
    /// are removed, and nothing was written in the drawing's folder.
    #[test]
    fn the_copy_is_made_before_the_move_and_removed_when_the_bin_shows_the_file() {
        let (dir, file, copies) = drawing("net-shown");
        let shelf = Shelf::default();
        let told = Arc::new(Mutex::new(Vec::<PathBuf>::new()));
        let (shown, folder, seen) = (shelf.clone(), copies.clone(), told.clone());
        let bin = netted(Some(copies.clone()), &shelf, move |path| {
            let kept = copies_in(&folder);
            assert_eq!(kept.len(), 1, "one copy before the move");
            assert_eq!(std::fs::read(&kept[0]).unwrap(), BYTES);
            assert_eq!(seen.lock().unwrap().as_slice(), kept.as_slice(), "its place was told before the move");
            assert!(index_of(&folder).contains(&*path.to_string_lossy()), "the index holds the full path");
            assert_eq!(std::fs::read_dir(path.parent().unwrap()).unwrap().count(), 1, "nothing was added beside the drawing");
            shown.put("new", path, now());
            std::fs::remove_file(path).unwrap();
        });
        let said = bin.take(&file, &|copy| told.lock().unwrap().push(copy.to_owned()));
        assert_eq!(said, Ok(Taken::InBin));
        assert_eq!(told.lock().unwrap().len(), 1);
        assert_eq!(copies_in(&copies), Vec::<PathBuf>::new());
        assert_eq!(index_of(&copies), "");
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A file that left its folder and that the bin does not show keeps its copy.
    #[test]
    fn a_file_the_bin_does_not_show_keeps_its_copy() {
        let (dir, file, copies) = drawing("net-gone");
        let bin = netted(Some(copies.clone()), &Shelf::default(), |path| std::fs::remove_file(path).unwrap());
        let Ok(Taken::NotShown { copy }) = bin.take(&file, &|_| {}) else { panic!("not kept") };
        assert!(!file.exists());
        assert_eq!(copy.parent(), Some(copies.as_path()));
        assert_eq!(std::fs::read(&copy).unwrap(), BYTES);
        let index = index_of(&copies);
        assert!(index.contains(&*file.to_string_lossy()) && index.contains(&*copy.file_name().unwrap().to_string_lossy()), "{index}");
        std::fs::remove_dir_all(&dir).ok();
    }

    /// "Found" is an item that was not listed before the move, deleted at or after it, with the file's name and folder (case ignored); a list that cannot be read
    /// finds nothing.
    #[test]
    fn only_a_new_item_of_that_name_and_folder_is_the_file() {
        type Put = fn(&Shelf, &Path);
        let others: [(&str, Put, Put); 5] = [
            // An older drawing of the same name and folder, listed before the move and after.
            ("older", |shelf, file| shelf.put("old", file, now()), |_, _| {}),
            ("name", |_, _| {}, |shelf, file| shelf.put("new", &file.with_file_name("other.vsdx"), now())),
            ("folder", |_, _| {}, |shelf, file| shelf.put("new", &file.parent().unwrap().with_file_name("plan.vsdx"), now())),
            ("time", |_, _| {}, |shelf, file| shelf.put("new", file, now() - 600)),
            ("nothing", |_, _| {}, |_, _| {}),
        ];
        for (what, before, during) in others {
            let (dir, file, copies) = drawing(&format!("net-other-{what}"));
            let shelf = Shelf::default();
            before(&shelf, &file);
            let shown = shelf.clone();
            let bin = netted(Some(copies.clone()), &shelf, move |path| {
                during(&shown, path);
                std::fs::remove_file(path).unwrap();
            });
            assert!(matches!(bin.take(&file, &|_| {}), Ok(Taken::NotShown { .. })), "{what}");
            assert_eq!(copies_in(&copies).len(), 1, "{what}");
            std::fs::remove_dir_all(&dir).ok();
        }
        // The name and the folder are compared with the case ignored, as Windows names files.
        let (dir, file, copies) = drawing("net-case");
        let shelf = Shelf::default();
        let shown = shelf.clone();
        let bin = netted(Some(copies.clone()), &shelf, move |path| {
            shown.put("new", path, now());
            shown.0.lock().unwrap().last_mut().unwrap().name = "PLAN.VSDX".into();
            std::fs::remove_file(path).unwrap();
        });
        assert_eq!(bin.take(&file, &|_| {}), Ok(Taken::InBin));
        std::fs::remove_dir_all(&dir).ok();
        // A list that cannot be read.
        let (dir, file, copies) = drawing("net-unread");
        let bin = DesktopBin::with_mover(
            "Recycle Bin",
            Box::new(|path| {
                std::fs::remove_file(path).unwrap();
                Ok(())
            }),
        )
        .with_safety_net(Some(copies.clone()), Box::new(|| Err("the list could not be read".to_owned())));
        assert!(matches!(bin.take(&file, &|_| {}), Ok(Taken::NotShown { .. })));
        std::fs::remove_dir_all(&dir).ok();
    }

    /// When no copy can be made, nothing is moved.
    #[test]
    fn with_no_copy_nothing_is_moved() {
        let (dir, file, _) = drawing("net-none");
        let blocked = dir.join("a-file");
        std::fs::write(&blocked, b"x").unwrap();
        for copies in [Some(blocked.join("deleted-copies")), None] {
            let calls = Arc::new(AtomicUsize::new(0));
            let counted = calls.clone();
            let bin = netted(copies, &Shelf::default(), move |_| {
                counted.fetch_add(1, Ordering::SeqCst);
            });
            let said = bin.take(&file, &|_| panic!("no copy was made")).unwrap_err();
            assert!(said.starts_with("no safety copy could be made: ") && !said.ends_with('.'), "{said}");
            assert_eq!(calls.load(Ordering::SeqCst), 0);
            assert_eq!(std::fs::read(&file).unwrap(), BYTES);
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A move that fails with the file still in its folder is a refusal, and its new copy goes: nothing was deleted. A move that fails and still took the file keeps the
    /// copy.
    #[test]
    fn a_move_that_fails_keeps_a_copy_only_if_the_file_is_gone() {
        let (dir, file, copies) = drawing("net-fails");
        let failing = |takes: bool| {
            DesktopBin::with_mover(
                "Recycle Bin",
                Box::new(move |path| {
                    if takes {
                        std::fs::remove_file(path).unwrap();
                    }
                    Err(trash::Error::Unknown { description: "Some operations were aborted".to_owned() })
                }),
            )
        };
        let bin = failing(false).with_safety_net(Some(copies.clone()), Shelf::default().listing());
        assert_eq!(bin.take(&file, &|_| {}).unwrap_err(), "the Recycle Bin could not take it (Some operations were aborted)");
        assert_eq!(std::fs::read(&file).unwrap(), BYTES);
        assert_eq!((copies_in(&copies).len(), index_of(&copies).as_str()), (0, ""));
        // The mover says all is well and the file is still there.
        let still = netted(Some(copies.clone()), &Shelf::default(), |_| {});
        let said = still.take(&file, &|_| {}).unwrap_err();
        assert!(said.contains("still in its folder"), "{said}");
        assert_eq!(copies_in(&copies).len(), 0);
        let bin = failing(true).with_safety_net(Some(copies.clone()), Shelf::default().listing());
        assert!(matches!(bin.take(&file, &|_| {}), Ok(Taken::NotShown { .. })));
        assert_eq!(copies_in(&copies).len(), 1);
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A copy is deleted when asked, with its line; nothing outside the folder of copies can be, nor the index. The copies still there are counted.
    #[test]
    fn a_copy_is_deleted_only_from_the_folder_of_copies() {
        let (dir, file, copies) = drawing("net-delete");
        let second = file.with_file_name("second.vsdx");
        std::fs::write(&second, BYTES).unwrap();
        let bin = netted(Some(copies.clone()), &Shelf::default(), |path| std::fs::remove_file(path).unwrap());
        assert_eq!(bin.kept_copies(), None);
        let mut kept = Vec::new();
        for drawing in [&file, &second] {
            let Ok(Taken::NotShown { copy }) = bin.take(drawing, &|_| {}) else { panic!("not kept") };
            kept.push(copy);
        }
        assert_eq!(bin.kept_copies(), Some((2, copies.clone())));
        let outside = dir.join("work").join("other.vsdx");
        std::fs::write(&outside, BYTES).unwrap();
        let lock = copies.join("index.txt.lock");
        assert!(lock.is_file(), "the index was locked");
        for refused in [outside.clone(), copies.join("index.txt"), lock, copies.join("..").join("deleted-copies"), copies.clone()] {
            assert!(bin.delete_copy(&refused).is_err(), "{}", refused.display());
        }
        assert_eq!(std::fs::read(&outside).unwrap(), BYTES);
        bin.delete_copy(&kept[0]).unwrap();
        assert!(!kept[0].exists() && kept[1].exists());
        let index = index_of(&copies);
        assert!(!index.contains("plan.vsdx") && index.contains("second.vsdx"), "{index}");
        assert_eq!(bin.kept_copies(), Some((1, copies.clone())));
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A sync program may make a file again where the moved one was, before the window looks. The copy then goes only when that file holds the copy's bytes, or the bin
    /// shows the file that was moved.
    #[test]
    fn a_file_made_again_where_the_moved_one_was_keeps_its_copy() {
        let first: Vec<u8> = (0..200_000_u32).map(|n| n.to_le_bytes()[0]).collect();
        let mut last_byte = first.clone();
        *last_byte.last_mut().unwrap() ^= 1;
        let again = [("shorter", b"new".to_vec()), ("same-length", vec![0; first.len()]), ("last-byte", last_byte)];
        for (what, made) in again {
            let (dir, file, copies) = drawing(&format!("net-again-{what}"));
            std::fs::write(&file, &first).unwrap();
            let bytes = made.clone();
            let bin = netted(Some(copies.clone()), &Shelf::default(), move |path| {
                std::fs::remove_file(path).unwrap();
                std::fs::write(path, &bytes).unwrap();
            });
            let said = bin.take(&file, &|_| {});
            let Ok(Taken::NotShown { copy }) = said else { panic!("{what}: the copy was not kept: {said:?}") };
            assert_eq!(std::fs::read(&copy).unwrap(), first, "{what}");
            assert_eq!(std::fs::read(&file).unwrap(), made, "{what}: the new file is not touched");
            std::fs::remove_dir_all(&dir).ok();
        }
        // A folder at the path is no file that holds the bytes.
        let (dir, file, copies) = drawing("net-again-folder");
        let bin = netted(Some(copies.clone()), &Shelf::default(), |path| {
            std::fs::remove_file(path).unwrap();
            std::fs::create_dir(path).unwrap();
        });
        assert!(matches!(bin.take(&file, &|_| {}), Ok(Taken::NotShown { .. })), "a folder");
        assert_eq!(copies_in(&copies).len(), 1, "a folder");
        std::fs::remove_dir_all(&dir).ok();
        // The bin shows the moved file: it is there, and the copy is not needed.
        let (dir, file, copies) = drawing("net-again-shown");
        let shelf = Shelf::default();
        let shown = shelf.clone();
        let bin = netted(Some(copies.clone()), &shelf, move |path| {
            shown.put("new", path, now());
            std::fs::remove_file(path).unwrap();
            std::fs::write(path, b"made again").unwrap();
        });
        assert_eq!(bin.take(&file, &|_| {}), Ok(Taken::InBin));
        assert_eq!((copies_in(&copies), index_of(&copies)), (Vec::<PathBuf>::new(), String::new()));
        std::fs::remove_dir_all(&dir).ok();
        // The very same bytes are at the path: nothing is lost whatever happened, so the copy goes.
        let (dir, file, copies) = drawing("net-again-same");
        let bin = netted(Some(copies.clone()), &Shelf::default(), |path| {
            std::fs::remove_file(path).unwrap();
            std::fs::write(path, BYTES).unwrap();
        });
        let said = bin.take(&file, &|_| {}).unwrap_err();
        assert!(said.contains("still in its folder"), "{said}");
        assert_eq!((copies_in(&copies), index_of(&copies)), (Vec::<PathBuf>::new(), String::new()));
        std::fs::remove_dir_all(&dir).ok();
        // A move that fails deleted nothing, whatever is at the path now.
        let (dir, file, copies) = drawing("net-again-failed");
        let bin = DesktopBin::with_mover(
            "Recycle Bin",
            Box::new(|path| {
                std::fs::write(path, b"saved while the move waited").unwrap();
                Err(trash::Error::Unknown { description: "Some operations were aborted".to_owned() })
            }),
        )
        .with_safety_net(Some(copies.clone()), Shelf::default().listing());
        assert!(bin.take(&file, &|_| {}).is_err());
        assert_eq!(copies_in(&copies), Vec::<PathBuf>::new());
        std::fs::remove_dir_all(&dir).ok();
    }

    /// The safety net of a window over the folder of copies `copies`.
    fn window_over(copies: &Path) -> SafetyNet {
        netted(Some(copies.to_owned()), &Shelf::default(), |_| {}).net.unwrap()
    }

    /// The index's lock file, opened as a window opens it.
    fn lock_file(copies: &Path) -> File {
        File::options().create(true).truncate(false).write(true).open(copies.join("index.txt.lock")).unwrap()
    }

    /// Two windows may delete at once. One takes a line out of the index while the other adds one: neither loses the other's.
    #[test]
    fn a_line_added_while_another_window_rewrites_the_index_is_kept() {
        let (dir, file, copies) = drawing("net-two-windows");
        let (second, third) = (file.with_file_name("second.vsdx"), file.with_file_name("third.vsdx"));
        std::fs::write(&second, BYTES).unwrap();
        std::fs::write(&third, BYTES).unwrap();
        let (one, mut other) = (window_over(&copies), window_over(&copies));
        // The second window waits as long as the first needs, however busy the machine.
        other.lock_tries = 3_000;
        let gone = one.keep(&file).unwrap();
        one.keep(&second).unwrap();
        std::fs::remove_file(&gone).unwrap();
        let adding = std::cell::RefCell::new(None);
        one.unlist_with(&gone, || {
            let free = lock_file(&copies).try_lock().is_ok();
            let third = third.clone();
            let add = move || other.keep(&third).map(|_| ());
            // A lock held by the first window makes the other wait for it, so it adds its line from a thread of its own.
            if free {
                add().unwrap();
            } else {
                *adding.borrow_mut() = Some(std::thread::spawn(add));
            }
        });
        if let Some(adding) = adding.into_inner() {
            adding.join().unwrap().unwrap();
        }
        let index = index_of(&copies);
        assert!(index.contains("second.vsdx") && index.contains("third.vsdx") && !index.contains("plan.vsdx"), "{index}");
        std::fs::remove_dir_all(&dir).ok();
    }

    /// While another holds the index's lock through every try, no line is taken out (a line that stays does no harm), and a new copy still gets its line.
    #[test]
    fn an_index_another_holds_keeps_its_lines_and_still_takes_new_ones() {
        let (dir, file, copies) = drawing("net-held");
        let second = file.with_file_name("second.vsdx");
        std::fs::write(&second, BYTES).unwrap();
        let mut net = window_over(&copies);
        net.lock_tries = 2;
        let gone = net.keep(&file).unwrap();
        let held = lock_file(&copies);
        held.try_lock().unwrap();
        net.forget(&gone);
        assert!(!gone.exists(), "the copy goes");
        net.keep(&second).unwrap();
        let index = index_of(&copies);
        assert!(index.contains("plan.vsdx") && index.contains("second.vsdx"), "{index}");
        drop(held);
        net.unlist(&gone);
        let index = index_of(&copies);
        assert!(!index.contains("plan.vsdx") && index.contains("second.vsdx"), "{index}");
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A link is moved with no copy: what it leads to stays.
    #[cfg(unix)]
    #[test]
    fn a_link_is_moved_with_no_copy() {
        let (dir, file, copies) = drawing("net-link");
        let link = file.with_file_name("link.vsdx");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        let bin = netted(Some(copies.clone()), &Shelf::default(), |path| std::fs::remove_file(path).unwrap());
        assert_eq!(bin.take(&link, &|_| panic!("a copy of a link")), Ok(Taken::InBin));
        assert_eq!(std::fs::read(&file).unwrap(), BYTES);
        assert!(!copies.exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A copy is named by when it was made, the file's name and eight hex digits of its folder, in under 120 characters, and keeps the file's type.
    #[test]
    fn a_copys_name_says_when_what_and_where_from() {
        let stamp = "20261203T231500Z";
        let name = copy_name(stamp, "plan.vsdx", r"C:\Users\p", 1);
        let hex = name.strip_prefix("20261203T231500Z_plan_").and_then(|rest| rest.strip_suffix(".vsdx")).unwrap();
        assert!(hex.len() == 8 && hex.chars().all(|c| c.is_ascii_hexdigit()), "{name}");
        assert_ne!(copy_name(stamp, "plan.vsdx", r"D:\other", 1), name);
        assert!(copy_name(stamp, "plan.vsdx", r"C:\Users\p", 2).ends_with("-2.vsdx"));
        for file in ["x".repeat(255), format!("{}.vsdx", "é".repeat(300)), format!("a.{}", "y".repeat(300))] {
            let long = copy_name(stamp, &file, r"C:\Users\p", 100);
            assert!(long.chars().count() < 120 && long.starts_with(stamp), "{} {long}", long.chars().count());
        }
        assert!(copy_name(stamp, &format!("{}.vsdx", "x".repeat(300)), "", 1).ends_with(".vsdx"));
        assert!(!copy_name(stamp, "a\u{7}\tb.vsdx", "", 1).chars().any(char::is_control));
    }

    /// macOS and Linux have no check of their own: their bins are asked as before.
    #[cfg(not(windows))]
    #[test]
    fn only_windows_has_a_check_of_its_own() {
        let bin = DesktopBin::system(None);
        for path in [r"\\server\share\plan.vsdx", r"\\.\C:\plan.vsdx", "/media/stick/plan.vsdx"] {
            assert_eq!((bin.check)(Path::new(path)), None, "{path}");
        }
    }

    /// On Windows the machine's bin knows a share by its text, before the folder is looked at and before the crate is asked.
    #[cfg(windows)]
    #[test]
    fn the_windows_bin_knows_a_share_without_asking_the_crate() {
        let bin = DesktopBin::system(None);
        let verdict = (bin.check)(Path::new(r"\\localhost\C$\diacraft-no-such-folder\plan.vsdx"));
        assert_eq!(verdict, Some(Verdict::NoBin("it is on a network path".to_owned())));
    }

    /// The probe's three paths, as they were measured on Windows (2026-12-03): the local path went to the Recycle Bin, and the other two were deleted for good.
    const PROBE_SHARE: &str = r"\\localhost\C$\Users\carlo\trash-probe-files\b.txt";
    const PROBE_EXTENDED: &str = r"\\?\UNC\localhost\C$\Users\carlo\trash-probe-files\c.txt";
    const PROBE_LOCAL: &str = r"C:\Users\carlo\trash-probe-files\a.txt";
    const PROBE_LOCAL_WHOLE: &str = r"\\?\C:\Users\carlo\trash-probe-files\a.txt";

    /// What Windows' check says of a file chosen as `chosen`, whose whole form is `whole`, on a machine whose drive roots `bins` hold a `$Recycle.Bin` and whose
    /// folders `mounts` lead to another volume.
    fn judged(chosen: &str, whole: &str, bins: &[&str], mounts: &[&str]) -> Option<Verdict> {
        no_recycle_bin(chosen, || Some(whole.to_owned()), |root| bins.contains(&root), |folder| !mounts.contains(&folder), |_| None)
    }

    /// The words of a verdict that offers a permanent delete. They follow "It cannot be moved because " in the second question and are cut with the rest of a status
    /// line.
    fn offered(verdict: Option<Verdict>) -> String {
        match verdict {
            Some(Verdict::NoBin(why)) => {
                assert!(!why.is_empty() && why.chars().count() <= 100 && !why.ends_with('.') && !why.chars().any(char::is_control), "{why}");
                why
            }
            other => panic!("no offer: {other:?}"),
        }
    }

    #[test]
    fn a_network_path_has_no_recycle_bin() {
        let every_bin = [r"C:\", r"Z:\"];
        for (chosen, whole) in [
            (PROBE_SHARE, r"\\?\UNC\localhost\C$\Users\carlo\trash-probe-files\b.txt"),
            (PROBE_EXTENDED, PROBE_EXTENDED),
            (r"//localhost/C$/Users/carlo/b.txt", r"\\?\UNC\localhost\C$\Users\carlo\b.txt"),
            (r"\\?\unc\server\share\plan.vsdx", r"\\?\UNC\server\share\plan.vsdx"),
            // A mapped network drive: its whole form is the share's.
            (r"Z:\plan.vsdx", r"\\?\UNC\server\share\plan.vsdx"),
            // A local path whose whole form is a share's.
            (r"C:\link\plan.vsdx", r"\\?\UNC\server\share\plan.vsdx"),
            // A share that is made whole to a drive is still a share: the text it was chosen by names one.
            (PROBE_SHARE, PROBE_LOCAL_WHOLE),
        ] {
            assert_eq!(offered(judged(chosen, whole, &every_bin, &[])), "it is on a network path", "{chosen} to {whole}");
        }
    }

    /// A share is known by its text: nothing on the network is looked at.
    #[test]
    fn a_share_is_known_without_a_look_at_the_network() {
        for chosen in [PROBE_SHARE, PROBE_EXTENDED] {
            let verdict = no_recycle_bin(
                chosen,
                || panic!("the share was visited"),
                |_| panic!("a drive was asked"),
                |_| panic!("a folder was asked"),
                |_| panic!("the settings were read"),
            );
            assert_eq!(offered(verdict), "it is on a network path", "{chosen}");
        }
    }

    #[test]
    fn a_device_or_volume_path_has_no_recycle_bin() {
        let volume = r"\\?\Volume{01234567-89ab-cdef-0123-456789abcdef}\plan.vsdx";
        for (chosen, whole) in [
            (r"\\.\C:\plan.vsdx", r"\\?\C:\plan.vsdx"),
            (r"\\?\GLOBALROOT\Device\HarddiskVolume1\plan.vsdx", r"\\?\C:\plan.vsdx"),
            (volume, volume),
            // A folder that leads to a volume with no drive letter.
            (r"C:\mnt\plan.vsdx", volume),
            (r"C:\plan.vsdx", r"\\.\PhysicalDrive0\plan.vsdx"),
        ] {
            assert_eq!(offered(judged(chosen, whole, &[r"C:\"], &[])), "its path does not lead to a drive letter", "{chosen} to {whole}");
        }
    }

    #[test]
    fn a_drive_with_no_recycle_bin_folder_has_no_recycle_bin() {
        let asked = std::cell::RefCell::new(Vec::new());
        let verdict = no_recycle_bin(
            r"E:\drawings\plan.vsdx",
            || Some(r"\\?\E:\drawings\plan.vsdx".to_owned()),
            |root| {
                asked.borrow_mut().push(root.to_owned());
                false
            },
            |_| true,
            |_| panic!("the settings were read"),
        );
        assert_eq!(offered(verdict), "no Recycle Bin was found on drive E:");
        assert_eq!(asked.into_inner(), [r"E:\"]);
    }

    #[test]
    fn a_drive_with_a_recycle_bin_folder_takes_the_file() {
        let asked = std::cell::RefCell::new(Vec::new());
        let folders = std::cell::RefCell::new(Vec::new());
        let verdict = no_recycle_bin(
            PROBE_LOCAL,
            || Some(PROBE_LOCAL_WHOLE.to_owned()),
            |root| {
                asked.borrow_mut().push(root.to_owned());
                true
            },
            |folder| {
                folders.borrow_mut().push(folder.to_owned());
                true
            },
            |_| None,
        );
        assert_eq!(verdict, None);
        assert_eq!(asked.into_inner(), [r"C:\"]);
        // Every folder on the way is looked at, and not the file or the drive's root.
        assert_eq!(folders.into_inner(), [r"\\?\C:\Users", r"\\?\C:\Users\carlo", r"\\?\C:\Users\carlo\trash-probe-files"]);
    }

    /// The bin asked about is that of the drive the file is really on: a substituted drive letter is judged by where it leads.
    #[test]
    fn the_whole_paths_drive_is_the_one_that_is_asked() {
        assert_eq!(judged(r"S:\plan.vsdx", r"\\?\C:\work\plan.vsdx", &[r"C:\"], &[]), None);
        assert_eq!(offered(judged(r"C:\link\plan.vsdx", r"\\?\E:\plan.vsdx", &[r"C:\"], &[])), "no Recycle Bin was found on drive E:");
    }

    /// A volume mounted in a folder is not the drive whose root was asked about.
    #[test]
    fn a_volume_mounted_in_a_folder_has_no_recycle_bin_that_is_shown() {
        let verdict = judged(r"C:\mounts\stick\plan.vsdx", r"\\?\C:\mounts\stick\plan.vsdx", &[r"C:\"], &[r"\\?\C:\mounts\stick"]);
        assert_eq!(offered(verdict), "a folder in its path leads to another volume");
    }

    /// The Recycle Bin is not known to take a path of 260 characters or more (as the shell is given it, without `\\?\`).
    #[test]
    fn a_path_of_260_characters_is_too_long_for_the_recycle_bin() {
        let at = |length: usize| {
            let name = "a".repeat(length - r"C:\".len());
            judged(&format!(r"C:\{name}"), &format!(r"\\?\C:\{name}"), &[r"C:\"], &[])
        };
        assert_eq!(at(30), None);
        assert_eq!(at(259), None);
        assert_eq!(offered(at(260)), "its path is longer than 259 characters");
        // The length is counted as Windows counts it: a character outside the first plane is two.
        let name = "\u{1F600}".repeat(130);
        assert_eq!(offered(judged(&format!(r"C:\{name}"), &format!(r"\\?\C:\{name}"), &[r"C:\"], &[])), "its path is longer than 259 characters");
    }

    /// A text that names no drive, share or device is never judged to have a bin, and neither is the top of a drive.
    #[test]
    fn what_does_not_say_which_drive_it_is_on_is_not_given_to_the_bin() {
        for (chosen, whole) in [
            ("plan.vsdx", "plan.vsdx"),
            (r"C:plan.vsdx", r"C:plan.vsdx"),
            (r"\plan.vsdx", r"\plan.vsdx"),
            ("", ""),
            // A whole form that is not the one `canonicalize` gives, and a drive that is no letter.
            (r"C:\plan.vsdx", r"C:\plan.vsdx"),
            (r"C:\plan.vsdx", r"\\?\1:\plan.vsdx"),
        ] {
            assert!(judged(chosen, whole, &[r"C:\", r"1:\"], &[]).is_some(), "{chosen:?} to {whole:?} was let through");
        }
        assert_eq!(judged(r"C:\", r"\\?\C:\", &[r"C:\"], &[]), Some(Verdict::Refused("it is the top of a drive".to_owned())));
    }

    #[test]
    fn a_folder_that_cannot_be_made_whole_is_a_plain_refusal() {
        let verdict = no_recycle_bin(PROBE_LOCAL, || None, |_| true, |_| true, |_| None);
        assert_eq!(verdict, Some(Verdict::Refused("its folder could not be reached".to_owned())));
    }

    /// The tester's over-limit drawing (Trash 3, 2026-12-04): 21,135,488 bytes, on a C: whose Recycle Bin was set to 16 MB.
    const OVERSIZE: u64 = 21_135_488;

    /// The shell skips an item it would destroy, and the crate answers with the item's reason (`COPYENGINE_E_RECYCLE_SIZE_TOO_BIG`, `0x80270037`, and
    /// `COPYENGINE_E_RECYCLE_FORCE_NUKE`, `0x80270036`, in the crate's words). With the file still in its folder that is a refusal in words, and the new copy and its
    /// line go. A crate that answers is handled as designed: the tester's copy, left with no words, came from a call that did not answer.
    #[test]
    fn a_move_the_shell_skips_is_a_refusal_and_its_copy_goes() {
        for (code, why) in
            [(0x8027_0037_u32, "the item is too large for the Recycle Bin"), (0x8027_0036, "the Recycle Bin is not available on this drive")]
        {
            let (dir, file, copies) = drawing(&format!("net-skipped-{code:x}"));
            let description = format!("windows error: {}: {why} ({code:#010x})", file.display());
            let given = description.clone();
            let bin = DesktopBin::with_mover(
                "Recycle Bin",
                Box::new(move |_| Err(trash::Error::Os { code: i32::from_ne_bytes(code.to_ne_bytes()), description: given.clone() })),
            )
            .with_safety_net(Some(copies.clone()), Shelf::default().listing());
            let told = Arc::new(AtomicUsize::new(0));
            let counted = told.clone();
            let said = bin
                .take(&file, &move |_| {
                    counted.fetch_add(1, Ordering::SeqCst);
                })
                .unwrap_err();
            assert!(said.starts_with("the Recycle Bin could not take it (windows error: ") && said.contains(why), "{said}");
            assert_eq!(told.load(Ordering::SeqCst), 1, "the copy was made first");
            assert_eq!(std::fs::read(&file).unwrap(), BYTES);
            assert_eq!((copies_in(&copies), index_of(&copies)), (Vec::<PathBuf>::new(), String::new()), "the copy and its line went");
            std::fs::remove_dir_all(&dir).ok();
        }
    }

    /// The tester's over-limit case on beast. The crate asks the shell with `FOF_WANTNUKEWARNING`, which "partially overrides FOF_NOCONFIRMATION"
    /// (Microsoft's words for `IFileOperation::SetOperationFlags`): for a file it would destroy, the shell asks a question of its own, and the call waits for its answer.
    /// A move that does not answer leaves exactly what the tester found: the file in its folder and not in the bin, a byte-identical copy, and one copy counted when the
    /// window starts again. Once the call answers, with the file still there, the copy goes.
    #[test]
    fn a_move_that_does_not_answer_leaves_the_file_and_its_copy_until_it_does() {
        let (dir, file, copies) = drawing("net-silent");
        let (release, held) = std::sync::mpsc::channel::<()>();
        let held = Mutex::new(held);
        let bin = DesktopBin::with_mover(
            "Recycle Bin",
            Box::new(move |_| {
                held.lock().unwrap().recv().ok();
                Err(trash::Error::Os { code: 0, description: "windows error: the operation was cancelled".to_owned() })
            }),
        )
        .with_safety_net(Some(copies.clone()), Shelf::default().listing());
        let bin = Arc::new(bin);
        let (told, copied) = std::sync::mpsc::channel::<PathBuf>();
        let moving = {
            let (bin, file) = (bin.clone(), file.clone());
            std::thread::spawn(move || bin.take(&file, &|copy| told.send(copy.to_owned()).unwrap()))
        };
        let copy = copied.recv_timeout(std::time::Duration::from_secs(20)).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(!moving.is_finished(), "the move has not answered");
        assert_eq!(std::fs::read(&file).unwrap(), BYTES, "the original stays where it was");
        assert_eq!(std::fs::read(&copy).unwrap(), BYTES, "a byte-identical copy");
        let restarted = netted(Some(copies.clone()), &Shelf::default(), |_| {});
        assert_eq!(restarted.kept_copies(), Some((1, copies.clone())), "a start counts one copy");
        release.send(()).unwrap();
        let said = moving.join().unwrap().unwrap_err();
        assert!(said.contains("cancelled"), "{said}");
        assert_eq!(copies_in(&copies), Vec::<PathBuf>::new());
        std::fs::remove_dir_all(&dir).ok();
    }

    /// The current user's settings for the drive's Recycle Bin say up front when it will not take a file. A file larger than the bin may hold, a bin set to
    /// remove files at once, and a policy that turns the bin off are told; a file within the limit is not (the bin makes room for it). Settings that could not be read say
    /// nothing, and today's flow (the safety copy and the move) follows.
    #[test]
    fn the_bins_settings_say_when_it_will_not_take_a_file() {
        let limited = Some(BinSettings { nuke: Some(0), capacity_mb: Some(16) });
        let words = |verdict: Option<String>| offered(verdict.map(Verdict::NoBin));
        assert_eq!(words(over_the_settings('c', OVERSIZE, false, limited)), "it is larger than the 16 MB the Recycle Bin of drive C: may hold");
        assert_eq!(over_the_settings('C', 1_000_000, false, limited), None);
        // The limit, less what the bin's own record and the drive's clusters may take.
        assert_eq!(over_the_settings('C', 16 * MB - LIMIT_SLACK, false, limited), None);
        assert!(over_the_settings('C', 16 * MB - LIMIT_SLACK + 1, false, limited).is_some());
        for nuke in [1, 2, u32::MAX] {
            let set = Some(BinSettings { nuke: Some(nuke), capacity_mb: Some(26_363) });
            assert_eq!(words(over_the_settings('D', 10, false, set)), "the Recycle Bin of drive D: is set to remove files at once", "{nuke}");
        }
        assert_eq!(words(over_the_settings('C', 10, true, limited)), "a policy of this computer turns the Recycle Bin off");
        assert_eq!(words(over_the_settings('C', 10, true, None)), "a policy of this computer turns the Recycle Bin off");
        // Nothing read, or nothing set.
        assert_eq!(over_the_settings('C', u64::MAX, false, None), None);
        assert_eq!(over_the_settings('C', u64::MAX, false, Some(BinSettings::default())), None);
        assert_eq!(over_the_settings('C', 10, false, Some(BinSettings { nuke: Some(0), capacity_mb: None })), None);
        // The largest limit does not overflow.
        let widest = Some(BinSettings { nuke: None, capacity_mb: Some(u32::MAX) });
        assert_eq!(over_the_settings('C', 1 << 40, false, widest), None);
        assert!(over_the_settings('C', u64::MAX, false, widest).is_some());
    }

    /// The settings are asked last, about the drive the file is really on, and only once every other look has let the file through.
    #[test]
    fn the_bins_settings_are_asked_last_about_the_drive_the_file_is_on() {
        let asked = std::cell::RefCell::new(Vec::new());
        let over = "it is larger than the 16 MB the Recycle Bin of drive C: may hold";
        let verdict = no_recycle_bin(
            r"S:\plan.vsdx",
            || Some(r"\\?\c:\work\plan.vsdx".to_owned()),
            |_| true,
            |_| true,
            |letter| {
                asked.borrow_mut().push(letter);
                Some(over.to_owned())
            },
        );
        assert_eq!(offered(verdict), over);
        assert_eq!(asked.into_inner(), ['C']);
        assert_eq!(no_recycle_bin(PROBE_LOCAL, || Some(PROBE_LOCAL_WHOLE.to_owned()), |_| true, |_| true, |_| None), None);
        let unasked = |letter: char| -> Option<String> { panic!("the settings of {letter}: were read") };
        let mounted = no_recycle_bin(r"C:\m\plan.vsdx", || Some(r"\\?\C:\m\plan.vsdx".to_owned()), |_| true, |_| false, unasked);
        assert_eq!(offered(mounted), "a folder in its path leads to another volume");
        let long = format!(r"C:\{}", "a".repeat(300));
        assert!(no_recycle_bin(&long, || Some(format!(r"\\?\{long}")), |_| true, |_| true, unasked).is_some());
    }

    /// The volume of a drive is found among the settings' subkeys by what its root is made whole to; a name that is no volume's is never made into a path, and only so many
    /// names are looked at.
    #[test]
    fn the_drives_volume_is_found_by_its_root() {
        let c = "{11111111-2222-3333-4444-555555555555}";
        let e = "{AAAAAAAA-bbbb-cccc-dddd-eeeeeeeeeeee}";
        let root_of = |volume: &str| {
            if volume == format!(r"\\?\Volume{c}\") {
                Some(r"\\?\C:\".to_owned())
            } else if volume == format!(r"\\?\Volume{e}\") {
                Some(r"\\?\e:\".to_owned())
            } else {
                None
            }
        };
        let names = || vec!["Junk".to_owned(), e.to_owned(), c.to_owned()];
        assert_eq!(volume_of_drive('c', names(), root_of).as_deref(), Some(c));
        assert_eq!(volume_of_drive('E', names(), root_of).as_deref(), Some(e));
        assert_eq!(volume_of_drive('D', names(), root_of), None);
        let asked = std::cell::RefCell::new(Vec::new());
        let odd = [
            r"..\..\x",
            "{x}",
            "{11111111-2222-3333-4444-55555555555}",
            "{11111111-2222-3333-4444-5555555555555}",
            "11111111-2222-3333-4444-555555555555",
        ];
        let found = volume_of_drive('C', odd.iter().map(|name| (*name).to_owned()).chain([format!(r"{c}\..")]), |volume| {
            asked.borrow_mut().push(volume.to_owned());
            Some(r"\\?\C:\".to_owned())
        });
        assert_eq!((found, asked.into_inner()), (None, Vec::<String>::new()));
        let looked = std::cell::Cell::new(0_usize);
        let many = (0..10_000_u32).map(|n| format!("{{{n:08x}-0000-0000-0000-000000000000}}"));
        let none = volume_of_drive('C', many, |_| {
            looked.set(looked.get() + 1);
            None
        });
        assert_eq!((none, looked.get()), (None, MOST_VOLUMES));
    }
}
