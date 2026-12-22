//! What a start remembers about graphics tests that never returned (public issue #17).
//!
//! A graphics driver that crashes the process, or blocks inside a call, while [`graphics::probe`](crate::graphics::probe) tests an adapter ends the start with nothing said, and
//! the next start tests the same adapter and ends the same way: the report was a Windows 10 laptop whose log stopped after the list of adapters, with Intel UHD Graphics through
//! Vulkan first in the order. The tries of [`fallback`](crate::fallback) only help when a try *returns* an error. So the start remembers across starts:
//!
//! - **A marker** ([`Store::begin`]): before an adapter is tested a small file, `graphics-testing.<process id>.txt`, is written in the settings folder (`%AppData%\diacraft` on
//!   Windows, next to `logs`) and flushed to the disk. It names the adapter (its [`Key`]: name and back end) and DiaCraft's version, and is removed when the test returns
//!   ([`Marker::done`]), pass or fail. It is **locked** while the test runs, so a start that finds a marker can tell whose it is: one it can lock belongs to a start that is gone
//!   (the process died, the driver hung and the person ended it, the machine went down); one it cannot lock belongs to a start that is still running, as when several
//!   drawings are opened from the file manager at once, and is not blamed on anything.
//! - **The left-out list** (`graphics-left-out.txt`): at the next start ([`Store::open`]) the adapter a marker of a gone start names is added to the list, with a line in the
//!   log, and every try of the start leaves out the adapters of the list ([`Memory`](crate::graphics::Memory)). The list also takes an adapter whose test timed out in this
//!   start ([`Store::leave_out`]). It holds at most [`MOST_LEFT_OUT`] adapters, lasts until DiaCraft's version changes (a newer build may have mended the driver's trouble) or the
//!   person starts `diacraft --reset-graphics` ([`Store::reset`]), and is never trusted: a file that is too long, not text, from another version or not ours is ignored with a
//!   line in the log, and a folder that cannot be written is a line in the log too. **None of this can stop a start.**
//!
//! A run with `DIACRAFT_NO_PREFS` (or no settings folder) keeps nothing on the disk: [`Store::default`] reads and writes no file, and what a start leaves out lives in its
//! [`Memory`](crate::graphics::Memory) alone.
//!
//! The files are text: [`HEADER`], a `version` line and one `testing <back end> <name>` (a marker) or `left-out <back end> <name>` line for each adapter. The reading and writing of that
//! text ([`format_file`], [`parse_file`]) is plain and tested without a disk.
use std::path::{Path, PathBuf};

/// The marker of a test that is running ([`Store::begin`]). Dropped without [`Marker::done`] it stays on the disk, as a crash leaves it (its lock goes with the handle).
#[derive(Debug)]
pub struct Marker {
    held: Option<(PathBuf, File)>,
}

impl Marker {
    /// The test returned: removes the marker. A marker that cannot be removed is a line in the log (the next start would blame the adapter).
    pub fn done(self) {
        if let Some((path, file)) = self.held {
            if let Err(why) = remove(&path) {
                log::warn!("graphics: {why}");
            }
            drop(file);
        }
}

/// Removes `path`; a file that is not there is removed already.
fn remove(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(format!("{} could not be removed: {e}", path.display())),
        _ => Ok(()),
    }
}

    }
}
