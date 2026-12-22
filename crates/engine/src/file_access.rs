//! The folders automation may read and write (gaps A2 and A5).
//!
//! `diacraft-cli mcp --automation-read-root <dir> --automation-write-root <dir>`, and `diacraft --control <port>` with the same flags, keep
//! the files an agent's commands reach to the folders the person granted; each flag may be given more than once. [`AutomationRoots`] holds the
//! folders of each kind. **Every file a command names goes through this module** (`crate::file` is the one place the engine meets the file
//! system, and each of its functions asks [`allow`] before it looks at the path): a read of `file.open`, `file.new` with a template file,
//! `stencil.open`, `insert.picture` and `orgchart.picture_set` is a read, and a `file.save`, `file.save_as`, `file.export`, `file.print` (and
//! `file.check_compatibility`, which asks what a save would do) is a write.
//!
//! * **The path is resolved before it is compared.** It is made absolute against the working directory, then its `..` and its links are
//!   followed (`std::fs::canonicalize`: symbolic links, and on Windows junctions and every other reparse point, in the way the system
//!   follows them), and for a file that is not there yet its nearest folder that is there is resolved and the rest must be plain names (a
//!   `..` below a missing folder is refused, **on Windows too, where the system would fold `nope\..` away by the look of the name** (each
//!   `..` is asked of the folder it steps out of first: `parent_steps_leave_folders`), and so is a link that leads nowhere, since a write through
//!   it would make the file where it points). The comparison is of the real path, by whole components (`/work2` is not inside `/work`).
//! * **What is opened is the real path**, not the name the caller gave, so a link that was put in the name's place after the check does not
//!   lead anywhere new; and the handle that was opened is looked at ([`verify_opened`]) before a byte is read from it. **Where the system says
//!   which file a handle is (`/proc/self/fd` on Linux) its answer is final**: a handle it places outside the roots is refused. Where it does
//!   not, the file's identity is asked: the handle must be the file now standing at the checked path, told by the device and the inode on Unix
//!   and by the volume serial number and the file index on Windows (`same_file::Handle`), and never by the size and the modified time, which
//!   another file put in the place can have as well. **A link standing at the path is looked at as itself and never followed**, so one put
//!   there after the check that the path has none is refused (`verify_by_identity`).
//! * **A write is at the folder's real path and the file's own name** ([`allow_entry`]), and **a link standing at the name is refused**
//!   ([`Refusal::Swapped`]): the save judged the name as a new file, or as the drawing's own file (which it reaches through its link, at the file
//!   the link leads to), so a link there when the file is written was put there since, and is never written through.
//! * **Read and write are separate.** A root given for one kind grants nothing of the other, and a kind with no root grants no access:
//!   [`Refusal::NotGranted`]. A root is a folder that exists when it is given, resolved once then.
//! * **A refusal is in words, names the rule and the flag that grants the folder, and never repeats the path** or says what is there
//!   ([`Refusal::words`]): a path outside every root is told as outside whether or not anything is there, so a program cannot use it to
//!   look about the machine.
//! * **Hostile paths cost a bounded walk**: a path of more than [`MOST_PATH_BYTES`] bytes or [`MOST_COMPONENTS`] parts, an empty one and one
//!   with a NUL are refused before the file system is asked anything, and the walk up from a path that is not there is at most two calls
//!   for each part ([`probes_made`] counts them).
//!
//! The roots are in force on a thread inside [`confine`], and in the whole process after [`confine_process`] (the command line's MCP
//! server, which is all agent), except inside [`unconfined`]: what the person at the keyboard does. **With no roots in force nothing is
//! checked**, as before: the programs put roots in force only when the person gave some.
//!
//! **What is not guarded.** A path is checked, then opened or written, and a program that can change the folders in between (swap a folder
//! for a link) could still win that race on a write: the roots keep an agent to the folders it was given, and are no defence against other
//! programs on the computer that already write there. The read side looks at what it opened, which closes the race for reads where the system
//! says which file a handle is (Linux), by its answer. Elsewhere it narrows it to what the file's identity cannot tell: the standard library gives
//! no real path for a handle, so a folder on the way that is swapped for a link and back between the three looks of `verify_by_identity` (two
//! swaps, each timed between two calls) could still lead them astray; and a hard link inside a root to a file outside is the same file, and is no
//! defence either; and the Windows file index is 64 bits, where ReFS names its files with 128, which has not been tried. A write looks at the name
//! just before the file is made, and the two looks are not one step.

pub mod request;
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::fmt;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, OnceLock};
    fn kind(self) -> &'static str {
        match self {
            Access::Read => "read",
            Access::Write => "write",
        }
    }
}
    /// An empty path, one with a NUL, one past [`MOST_PATH_BYTES`] or [`MOST_COMPONENTS`], or (Windows) a device name.
}
    read: Vec<Root>,
    write: Vec<Root>,
}

    fn of(&self, access: Access) -> &[Root] {
    fn verify(&self, file: &std::fs::File, checked: &Path, access: Access) -> Result<(), Refusal> {
/// Where the roots are in force on a thread ([`confine`], [`unconfined`]).
#[derive(Clone, Debug)]
enum Scope {
    Confined(Arc<AutomationRoots>),
    Unconfined,
}

thread_local! {
    /// This thread's scope; `None`: the process's roots ([`confine_process`]).
    static SCOPE: RefCell<Option<Scope>> = const { RefCell::new(None) };
    /// The calls to the file system `resolve` has made on this thread ([`probes_made`]).
    static PROBES: Cell<u64> = const { Cell::new(0) };
}

/// The roots in force in every thread outside [`confine`] and [`unconfined`].
static PROCESS: OnceLock<Arc<AutomationRoots>> = OnceLock::new();

/// Puts `roots` in force in the whole process, for good. `false` when roots were in force already (they stay as they were).
pub fn confine_process(roots: Arc<AutomationRoots>) -> bool {
    PROCESS.set(roots).is_ok()
}
struct Restore(Option<Scope>);
/// Runs `f` with `roots` in force on this thread (`None`: as things stand, which is the process's roots or none).
pub fn confine<T>(roots: Option<&Arc<AutomationRoots>>, f: impl FnOnce() -> T) -> T {
    match roots {
        Some(r) => with_scope(Some(Scope::Confined(r.clone())), f),
        None => f(),
    }
}

/// Runs `f` with no roots in force on this thread: what the person at the keyboard does, and the window's own work with the paths it holds (the stencils it opened).
    /// when that holds roots, and unconfined when it holds none**. Work that a request started stays under the request's roots, whatever the thread that repeats it is under,
            Some(Scope::Confined(_)) => with_scope(self.0, f),
            _ => with_scope(Some(Scope::Unconfined), f),
        }
    }

    /// Runs `f` in the captured scope **unless roots are in force already, which it never loosens**: for a card that is answered in a frame after the one that raised it.
    /// A card a request raised is answered under the request's roots, by whoever answers it; a card the person raised and a request answers is answered under the roots
    /// of the frame that answers.
    pub fn run_beneath<T>(self, f: impl FnOnce() -> T) -> T {
        if current().is_some() { f() } else { with_scope(self.0, f) }
    }
}

    match SCOPE.with(|s| s.borrow().clone()) {
        Some(Scope::Confined(r)) => Some(r),
        Some(Scope::Unconfined) => None,
        None => PROCESS.get().cloned(),
    }
}

/// The path to use for `access` to `path`: the real path, inside a root, when roots are in force; `path` as it is when none are.
        None => Ok(path.to_path_buf()),
/// never written through (see [`AutomationRoots::check_entry`]); `path` as it is when no roots are in force.
        None => Ok(path.to_path_buf()),
    }
/// How many calls to the file system [`AutomationRoots::check`] has made on this thread, for the tests that hold a hostile path to a bounded walk (a count does not move with
    PROBES.with(Cell::get)
}

fn same_component_with(a: Component, b: Component, fold_prefix: bool) -> bool {
#[cfg(test)]
mod tests;
