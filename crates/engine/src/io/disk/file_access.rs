
pub use request::{READ_ENV, READ_FLAG, RootRequest, WRITE_ENV, WRITE_FLAG};


/// One folder that is granted: the real folder, and its name as it was given, made absolute.
#[derive(Debug)]
struct Root {
    /// The folder made absolute with its links followed: what real paths are compared with.
    resolved: PathBuf,
    /// The folder as given, made absolute and not resolved: a path that cannot be resolved is told apart from one outside by comparing its name with this (and with `resolved`).
    given: PathBuf,
    /// `resolved` without Windows' `\\?\` prefix, for people.
    shown: String,
}

impl Root {
    /// The folder at `path`, which must be there.
    fn open(path: &Path, access: Access) -> Result<Root, String> {
        let words = |why: &str| format!("cannot use the automation {} root `{}`: {why}", access.kind(), crate::shown(&path.to_string_lossy(), 200));
        let resolved = std::fs::canonicalize(path).map_err(|e| words(&e.to_string()))?;
        if !resolved.is_dir() {
            return Err(words("it is not a folder"));
        }
        let given = std::path::absolute(path).map_err(|e| words(&e.to_string()))?;
        let shown = plain(&resolved).to_string_lossy().into_owned();
        Ok(Root { resolved, given, shown })
    }
}

fn with_scope<T>(scope: Option<Scope>, f: impl FnOnce() -> T) -> T {
    let _restore = Restore(SCOPE.with(|s| s.replace(scope)));
    f()
}

pub fn unconfined<T>(f: impl FnOnce() -> T) -> T {
    with_scope(Some(Scope::Unconfined), f)
}

/// The roots in force on this thread, if any.
pub fn current() -> Option<Arc<AutomationRoots>> {
pub fn allow(path: &Path, access: Access) -> Result<PathBuf, Refusal> {
    match current() {
        Some(roots) => roots.check(path, access),
    }
}

/// The path to write the file at `path` by: [`allow`] with the file's name kept apart from the real path of its folder, so that **a link standing at the name is refused** and
pub fn allow_entry(path: &Path, access: Access) -> Result<PathBuf, Refusal> {
    match current() {
        Some(roots) => roots.check_entry(path, access),
}

/// Looks at what `file` opened, when roots are in force: `checked` is the real path [`allow`] gave, and the file opened at it must be a file inside a root of the kind. A link put
/// in the path's place between the check and the open (or a folder on its way turned into a link) is [`Refusal::Swapped`]. With no roots in force it asks nothing.
pub fn verify_opened(file: &std::fs::File, checked: &Path, access: Access) -> Result<(), Refusal> {
    match current() {
        Some(roots) => roots.verify(file, checked, access),
        None => Ok(()),
    }
}

/// Whether `file`, which was opened, is the file standing at `checked`, by the identity the system gives a file (an error in asking is no). **A link standing at `checked` is
/// looked at as itself and never followed**: it is no regular file, and not the file it leads to.
#[cfg(unix)]
fn is_the_file_at(file: &std::fs::File, checked: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    // What `same_file::Handle` compares on Unix (the device and the inode), from a look at the path that does not follow a link at its end, and not a second open of it: a path
    // opened for reading follows a link and waits for a writer when a pipe was put in its place (`file.rs` opens without waiting for the same reason).
    matches!((file.metadata(), std::fs::symlink_metadata(checked)), (Ok(a), Ok(b)) if b.file_type().is_file() && a.dev() == b.dev() && a.ino() == b.ino())
}

/// [`is_the_file_at`] on Windows: the volume serial number and the file index, through `same_file::Handle`, of the file the path opens **as itself**.
#[cfg(windows)]
fn is_the_file_at(file: &std::fs::File, checked: &Path) -> bool {
    use std::os::windows::fs::OpenOptionsExt;
    // FILE_FLAG_BACKUP_SEMANTICS lets a folder be opened too (and refused below), and FILE_FLAG_OPEN_REPARSE_POINT opens a symbolic link or a junction standing at the path as
    // itself and does not follow it.
    const BACKUP_SEMANTICS: u32 = 0x0200_0000;
    const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    let there = std::fs::OpenOptions::new().read(true).custom_flags(BACKUP_SEMANTICS | OPEN_REPARSE_POINT).open(checked);
    let Ok(there) = there else { return false };
    if !there.metadata().is_ok_and(|meta| meta.file_type().is_file()) {
        return false;
    }
    // `Handle::from_file` takes the file it is given, so the opened file gives a duplicate of its handle, which is the same open file. Both handles are held while they are
    // compared, as a file index is only stable while a handle to the file is open.
    let opened = file.try_clone().and_then(same_file::Handle::from_file);
    matches!((opened, same_file::Handle::from_file(there)), (Ok(a), Ok(b)) if a == b)
}

/// [`is_the_file_at`] where there is no identity to ask: no file is shown to be the one that was checked.
#[cfg(not(any(unix, windows)))]
fn is_the_file_at(_file: &std::fs::File, _checked: &Path) -> bool {
    false
}

/// The real path of the file a handle holds, as the kernel gives it (`/proc/self/fd`); `None` where `/proc` is not there.
#[cfg(target_os = "linux")]
fn linux_real_path(file: &std::fs::File) -> Option<PathBuf> {
    use std::os::fd::AsRawFd;
    std::fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd())).ok()
}

/// Whether `path` (resolved) is `root` or inside it, part by part.
fn inside(path: &Path, root: &Path) -> bool {
    let mut path = path.components();
    root.components().all(|r| path.next().is_some_and(|p| same_component_with(p, r, cfg!(windows))))
}

/// `path` without Windows' `\\?\` prefix (which `canonicalize` adds), for people to read.
fn plain(path: &Path) -> PathBuf {
    if !cfg!(windows) {
        return path.to_path_buf();
    }
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    match text.strip_prefix(r"\\?\") {
        Some(rest) => PathBuf::from(rest),
        None => path.to_path_buf(),
    }
}

