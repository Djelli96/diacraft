//! The list of recent drawings: what the window remembers of the drawings a person opens and saves, kept apart from the
//! settings in a file of its own, `recent.toml`, in the platform's folder for state (the owner's ruling of 2026-11-29).
//!
//! **What an entry holds**: the path as the system gave it (absolute, not resolved through links), the time it was last opened or saved (UTC), whether it is on
//! the recent list and whether it is a favourite. Nothing else: no file contents, no picture, no property read from the file. **The list is the person's own data**
//! Nothing in this module writes a path of the list into a note, a log line or an error; a note names `recent.toml` and counts, never an entry.
//!
//! **Order**: newest first by the stored time, and an entry stored at the same time as another comes before it when it was added later. An entry stored with a time
//! in the future (a clock that was wrong) is listed by that time.
//!
//! **Length**: the list keeps at most [`MAX_RECENT`] recent entries and [`MAX_FAVORITES`] favourites, newest first; a favourite stays a favourite
//! when it drops off the recent list. **The number of the Options box** ([`RecentStore::set_limit`]) **changes only how many rows show, never what is kept**:
//! 0 shows none and forgets none, and the number writes nothing to the file (the census, 2026-11-29).
//!
//! **Favourites are listed by file name**, ascending, case ignored (observed), and the path decides between two of one name.
//!
//! **The file is hostile input**, as `config.toml` is: [`parse`] reads it within [`MAX_RECENT_FILE_BYTES`], drops an entry whose path is not absolute, is longer than
//! [`MAX_PATH_BYTES`], holds a control character or repeats an earlier one, keeps at most the caps, and says what it dropped in one sentence. The desktop's side, where the file
//! lives and how it is read, locked and written, is `recent_disk.rs`.
//!
//! **Who changes it.** The window, and only for what the person does in it: the window calls [`RecentStore::add`] after an open or a save that was the person's.
//! The command line and the MCP server keep no list, and the browser version has none: its store is [`RecentStore::off`].

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub use jiff::Timestamp;
pub use jiff::tz::TimeZone;
use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, value};

/// The name of the list's file.
pub const RECENT_FILE: &str = "recent.toml";

/// The lock file two windows take before they change the list, beside it.
pub const RECENT_LOCK: &str = "recent.toml.lock";

/// The most bytes of `recent.toml`: a larger file is moved aside unread. Fifty entries of long paths take about 30 KiB.
pub const MAX_RECENT_FILE_BYTES: usize = 256 * 1024;

/// The most recent entries the list holds and a file is read for.
pub const MAX_RECENT: usize = 50;

/// The most favourites the list holds and a file is read for.
pub const MAX_FAVORITES: usize = 100;

/// The most changes that wait to be written at once (a write that keeps failing keeps no more).
pub const MAX_PENDING: usize = 256;

/// The longest path an entry may have, in bytes.
pub const MAX_PATH_BYTES: usize = 4_096;

/// The version of the file's layout this build writes (a file with a larger one is read as far as it is understood and never written over).
pub const RECENT_VERSION: u32 = 1;

/// The least time between two writes of the list that are not asked for at once.
pub const WRITE_EVERY: Duration = Duration::from_secs(1);

/// Whether two paths that differ only in case name the same drawing here: on Windows and macOS, whose usual file systems ignore case.
pub const FOLD_CASE: bool = cfg!(any(windows, target_os = "macos"));

/// One drawing of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentEntry {
    /// The path as the system gave it: absolute, valid UTF-8, at most [`MAX_PATH_BYTES`], no control character.
    pub path: String,
    /// When it was last opened or saved, in UTC.
    pub at: Timestamp,
    /// Whether it is on the recent list (it may have dropped off it and stayed a favourite).
    pub recent: bool,
    /// Whether the person marked it as a favourite (shown).
    pub favorite: bool,
}

/// A change to the list, as a window makes it and as it is merged into the file another window may have changed meanwhile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecentChange {
    /// The drawing at `path` was opened or saved at `at`: it is put at the top of the recent list.
    Add { path: String, at: Timestamp },
    /// Remove from list: the entry goes from the recent list and from the favourites.
    Remove { path: String },
    /// Clear non-favorite items: every entry that is not a favourite goes.
    Clear,
    /// Add to Favorites or Remove from Favorites.
    Favorite { path: String, on: bool, at: Timestamp },
}

impl RecentChange {
    /// The path of the drawing the change is about; a Clear is about none.
    fn path(&self) -> Option<&str> {
        match self {
            RecentChange::Add { path, .. } | RecentChange::Remove { path } | RecentChange::Favorite { path, .. } => Some(path),
            RecentChange::Clear => None,
        }
    }
}

/// Whether `later` leaves nothing of what `earlier` did to the drawings `later` is about. An opening is never void: it may have pushed the oldest row off a
/// full list, and only a change made on the same state as it can push that row off again (the adjacent openings of [`RecentStore::queue`] excepted).
fn voids(later: &RecentChange, earlier: &RecentChange) -> bool {
    let same = || later.path().zip(earlier.path()).is_some_and(|(a, b)| same_path(a, b, FOLD_CASE));
    match (later, earlier) {
        (RecentChange::Clear, RecentChange::Clear) => true,
        (RecentChange::Favorite { .. }, RecentChange::Favorite { .. }) => same(),
        // A removal leaves nothing of the drawing.
        (RecentChange::Remove { .. }, RecentChange::Favorite { .. } | RecentChange::Remove { .. }) => same(),
        _ => false,
    }
}

/// Whether what was made after `earlier` depends on it, so that it waits though `later` voids it. `cleared`: a Clear was made since `earlier`; `marked`: another drawing
/// than the one `later` is about was marked as a favourite since; `opened`: a drawing was opened since.
///
/// A Clear keeps the favourites of its moment: a drawing marked after a Clear was cleared by it first, so the Clear waits. A Clear after a word on a favourite keeps the
/// drawing or lets it go by that word, so the word waits, unless `later` removes the drawing. An unmark or a removal frees a place on a full list of [`MAX_FAVORITES`],
/// which a later mark of another drawing may need. A removal frees a place on the recent list, and a Clear frees the places of the rows it takes off it: an opening after
/// either fills one of those places, so letting the removal or the Clear go would make that opening push off a row the window kept.
fn needed(earlier: &RecentChange, later: &RecentChange, cleared: bool, marked: bool, opened: bool) -> bool {
    match earlier {
        RecentChange::Add { .. } => false,
        RecentChange::Clear => marked || opened,
        RecentChange::Favorite { on, .. } => (cleared && !matches!(later, RecentChange::Remove { .. })) || (!on && marked),
        RecentChange::Remove { .. } => marked || opened,
    }
}

/// Why a change was refused, in words.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RecentError {
    /// The store keeps no list (`DIACRAFT_NO_PREFS`, the browser version).
    #[error("DiaCraft keeps no list of recent drawings in this run")]
    Off,
    /// The path cannot be an entry: not absolute, too long, a control character, not text.
    #[error("the drawing's path cannot be kept in the list of recent drawings: {0}")]
    BadPath(&'static str),
    /// [`MAX_FAVORITES`] favourites are kept already.
    #[error("the list keeps no more than {MAX_FAVORITES} favourites: remove one first")]
    FavoritesFull,
}

/// Why a path cannot be an entry, in words that name no path: `None` when it can.
pub fn path_problem(path: &str) -> Option<&'static str> {
    if path.len() > MAX_PATH_BYTES {
        Some("it is longer than 4,096 bytes")
    } else if path.chars().any(char::is_control) {
        Some("it holds a control character")
    } else if !Path::new(path).is_absolute() {
        Some("it is not an absolute path")
    } else {
        None
    }
}

/// Whether `a` and `b` name one entry: as text, ignoring case where `fold` says the file system does. No link is resolved.
pub fn same_path(a: &str, b: &str, fold: bool) -> bool {
    if fold { a == b || a.to_lowercase() == b.to_lowercase() } else { a == b }
}

/// The list itself: entries newest first, with the rules of the module. No file, no clock: a value a store holds and a change edits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentList {
    entries: Vec<RecentEntry>,
}

impl RecentList {
    /// Every entry, newest first: those on the recent list and the favourites that dropped off it.
    pub fn entries(&self) -> &[RecentEntry] {
        &self.entries
    }

    /// The entries on the recent list, newest first.
    pub fn recent(&self) -> impl Iterator<Item = &RecentEntry> {
        self.entries.iter().filter(|e| e.recent)
    }

    /// The favourites, by file name, ascending and with case ignored, then by path (observed).
    pub fn favorites(&self) -> impl Iterator<Item = &RecentEntry> {
        let mut favorites: Vec<&RecentEntry> = self.entries.iter().filter(|e| e.favorite).collect();
        favorites.sort_by_cached_key(|e| (name_text(&e.path).to_lowercase(), e.path.clone()));
        favorites.into_iter()
    }

    /// The entry of `path`, if there is one.
    pub fn find(&self, path: &str) -> Option<&RecentEntry> {
        self.entries.iter().find(|e| same_path(&e.path, path, FOLD_CASE))
    }

    fn position(&self, path: &str, fold: bool) -> Option<usize> {
        self.entries.iter().position(|e| same_path(&e.path, path, fold))
    }

    /// Puts `entry` in its place by time: before the first entry that is not newer, so that one stored at the same time as another comes first.
    fn insert(&mut self, entry: RecentEntry) {
        let at = self.entries.iter().position(|e| e.at <= entry.at).unwrap_or(self.entries.len());
        self.entries.insert(at, entry);
    }

    /// Makes `change`, as the module says, keeping at most [`MAX_RECENT`] recent entries and [`MAX_FAVORITES`] favourites. A change that cannot be made (a path that is no
    /// entry, a favourite past the cap) changes nothing.
    pub fn apply(&mut self, change: &RecentChange) {
        self.apply_with(change, FOLD_CASE);
    }

    fn apply_with(&mut self, change: &RecentChange, fold: bool) {
        match change {
            RecentChange::Add { path, at } => {
                if path_problem(path).is_some() {
                    return;
                }
                let favorite = match self.position(path, fold) {
                    Some(i) => self.entries.remove(i).favorite,
                    None => false,
                };
                self.insert(RecentEntry { path: path.clone(), at: *at, recent: true, favorite });
            }
            RecentChange::Remove { path } => self.entries.retain(|e| !same_path(&e.path, path, fold)),
            RecentChange::Clear => self.entries.retain(|e| e.favorite),
            // A favourite past the cap changes nothing: the list another window made full meanwhile keeps its favourites.
            RecentChange::Favorite { path, on: true, .. } if self.full_of_favorites(path, fold) => {}
            RecentChange::Favorite { path, on, at } => match (self.position(path, fold), *on) {
                (Some(i), true) => {
                    if let Some(e) = self.entries.get_mut(i) {
                        e.favorite = true;
                    }
                }
                (Some(i), false) => {
                    if let Some(e) = self.entries.get_mut(i) {
                        e.favorite = false;
                    }
                }
                // Another window took it off the list meanwhile: it comes back as a favourite alone.
                (None, true) if path_problem(path).is_none() => {
                    self.insert(RecentEntry { path: path.clone(), at: *at, recent: false, favorite: true })
                }
                (None, _) => {}
            },
        }
        self.trim();
    }

    /// At most [`MAX_RECENT`] recent entries and [`MAX_FAVORITES`] favourites, the newest kept; an entry that is neither goes.
    fn trim(&mut self) {
        let (mut recent, mut favorites) = (0_usize, 0_usize);
        for e in &mut self.entries {
            if e.recent {
                recent += 1;
                e.recent = recent <= MAX_RECENT;
            }
            if e.favorite {
                favorites += 1;
                e.favorite = favorites <= MAX_FAVORITES;
            }
        }
        self.entries.retain(|e| e.recent || e.favorite);
    }

    /// Whether `on` for `path` would take the favourites past [`MAX_FAVORITES`].
    pub fn favorites_full(&self, path: &str) -> bool {
        self.full_of_favorites(path, FOLD_CASE)
    }

    fn full_of_favorites(&self, path: &str, fold: bool) -> bool {
        self.position(path, fold).and_then(|i| self.entries.get(i)).is_none_or(|e| !e.favorite)
            && self.entries.iter().filter(|e| e.favorite).count() >= MAX_FAVORITES
    }
}

/// What reading a file's text gave.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parsed {
    /// What was read.
    pub list: RecentList,
    /// What was dropped, in one sentence for the person, or nothing.
    pub note: Option<String>,
    /// The file was written by a newer build: it is read as far as it is understood, and never written over.
    pub newer: Option<u32>,
}

/// Why a file's text is not a list at all: it is moved aside unread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// More than [`MAX_RECENT_FILE_BYTES`].
    TooBig(usize),
    /// Not UTF-8.
    NotText,
    /// Not TOML.
    NotToml,
}

impl Unreadable {
    /// What is wrong, in words, for a note that ends with what was done about it.
    pub fn words(&self) -> String {
        match self {
            Unreadable::TooBig(n) => format!("{RECENT_FILE} is {n} bytes, more than the {MAX_RECENT_FILE_BYTES} bytes the list may take"),
            Unreadable::NotText => format!("{RECENT_FILE} is not text (UTF-8)"),
            Unreadable::NotToml => format!("{RECENT_FILE} is not valid TOML"),
        }
    }
}

/// What entries were dropped, by why.
#[derive(Default)]
struct Dropped {
    past_caps: usize,
    not_absolute: usize,
    too_long: usize,
    control: usize,
    repeated: usize,
    no_time: usize,
    not_an_entry: usize,
}

impl Dropped {
    fn sentence(&self) -> Option<String> {
        let parts: Vec<String> = [
            (self.past_caps, format!("past the {MAX_RECENT} recent drawings and {MAX_FAVORITES} favourites it keeps")),
            (self.not_absolute, "with a path that is not absolute".to_owned()),
            (self.too_long, format!("with a path longer than {MAX_PATH_BYTES} bytes")),
            (self.control, "with a control character in the path".to_owned()),
            (self.repeated, "that repeated an earlier one".to_owned()),
            (self.no_time, "with no time that can be read".to_owned()),
            (self.not_an_entry, "that were not entries".to_owned()),
        ]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, why)| format!("{n} {why}"))
        .collect();
        if parts.is_empty() {
            return None;
        }
        Some(format!("entries of the list of recent drawings were left out ({}): {}", RECENT_FILE, parts.join(", ")))
    }
}

/// Reads the bytes of `recent.toml` as the module says: `Err` for a file that is not a list at all (it is moved aside unread), else the list, with one sentence for what it
/// dropped. Never panics, and costs at most a pass over the bytes and a sort of what they hold.
pub fn parse(bytes: &[u8]) -> Result<Parsed, Unreadable> {
    parse_with(bytes, FOLD_CASE)
}

fn parse_with(bytes: &[u8], fold: bool) -> Result<Parsed, Unreadable> {
    if bytes.len() > MAX_RECENT_FILE_BYTES {
        return Err(Unreadable::TooBig(bytes.len()));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| Unreadable::NotText)?;
    let doc: DocumentMut = text.parse().map_err(|_| Unreadable::NotToml)?;
    let version = doc.get("version").and_then(Item::as_integer).and_then(|v| u32::try_from(v).ok()).unwrap_or(RECENT_VERSION);
    let mut dropped = Dropped::default();
    let mut read: Vec<RecentEntry> = Vec::new();
    if let Some(item) = doc.get("drawing") {
        match item.as_array_of_tables() {
            Some(tables) => {
                for table in tables.iter() {
                    match entry_of(table) {
                        // Neither on the list nor a favourite: nothing to keep, and nothing wrong.
                        Ok(entry) if !entry.recent && !entry.favorite => {}
                        Ok(entry) if read.iter().any(|e| same_path(&e.path, &entry.path, fold)) => dropped.repeated += 1,
                        Ok(entry) => read.push(entry),
                        Err(Bad::NotAbsolute) => dropped.not_absolute += 1,
                        Err(Bad::TooLong) => dropped.too_long += 1,
                        Err(Bad::Control) => dropped.control += 1,
                        Err(Bad::NoTime) => dropped.no_time += 1,
                        Err(Bad::NotAnEntry) => dropped.not_an_entry += 1,
                    }
                }
            }
            None => dropped.not_an_entry += 1,
        }
    }
    // Newest first, the file's order kept for entries of one time; then the caps, which keep the newest.
    read.sort_by_key(|e| std::cmp::Reverse(e.at));
    let before = read.len();
    let mut list = RecentList { entries: read };
    list.trim();
    let kept_flags = list.entries.len();
    dropped.past_caps = before.saturating_sub(kept_flags);
    Ok(Parsed { list, note: dropped.sentence(), newer: (version > RECENT_VERSION).then_some(version) })
}

enum Bad {
    NotAbsolute,
    TooLong,
    Control,
    NoTime,
    NotAnEntry,
}

fn entry_of(table: &Table) -> Result<RecentEntry, Bad> {
    let path = table.get("path").and_then(Item::as_str).ok_or(Bad::NotAnEntry)?;
    if path.len() > MAX_PATH_BYTES {
        return Err(Bad::TooLong);
    }
    if path.chars().any(char::is_control) {
        return Err(Bad::Control);
    }
    if !Path::new(path).is_absolute() {
        return Err(Bad::NotAbsolute);
    }
    let at = table.get("at").and_then(Item::as_str).and_then(|t| t.parse::<Timestamp>().ok()).ok_or(Bad::NoTime)?;
    let recent = table.get("recent").and_then(Item::as_bool).unwrap_or(true);
    let favorite = table.get("favorite").and_then(Item::as_bool).unwrap_or(false);
    Ok(RecentEntry { path: path.to_owned(), at, recent, favorite })
}

/// The text of `recent.toml` for `list`: a comment that says what the file is, the version, and an entry to a `[[drawing]]` table, newest first.
pub fn render(list: &RecentList) -> String {
    let mut doc = DocumentMut::new();
    doc.insert("version", value(i64::from(RECENT_VERSION)));
    let mut tables = ArrayOfTables::new();
    for e in &list.entries {
        let mut t = Table::new();
        t.insert("path", value(e.path.as_str()));
        t.insert("at", value(e.at.to_string()));
        t.insert("recent", value(e.recent));
        t.insert("favorite", value(e.favorite));
        tables.push(t);
    }
    if !tables.is_empty() {
        doc.insert("drawing", Item::ArrayOfTables(tables));
    }
    format!(
        "# DiaCraft's list of recent drawings. It is kept on this computer only and sent nowhere.\n# Delete this file to clear the list.\n{}",
        doc
    )
}

/// The label of an entry's time (DiaCraft until RQ1 answers): the time of day (`14:05`) for an entry of today, `Yesterday` for one of yesterday, and the date
/// (`2026-11-27`) before that, and for one in the future. **Told in `zone`**, the machine's time zone (the owner's ruling of 2026-11-29: local time; stored times
/// stay UTC): each time with the zone's offset at that time, so that a time from before a change of summer time is told as the clock then said it.
pub fn when_text(at: Timestamp, now: Timestamp, zone: &TimeZone) -> String {
    let (then, today) = (zone.to_datetime(at), zone.to_datetime(now));
    let date = || format!("{:04}-{:02}-{:02}", then.year(), then.month(), then.day());
    if at > now {
        return date();
    }
    if then.date() == today.date() {
        return format!("{:02}:{:02}", then.hour(), then.minute());
    }
    if today.date().yesterday().ok() == Some(then.date()) {
        return "Yesterday".to_owned();
    }
    date()
}

/// The folder of `path` as a row shows it: in full, with a folder under `home` written from `~` on Linux and macOS.
pub fn folder_text(path: &str, home: Option<&Path>) -> String {
    let folder = Path::new(path).parent().map_or_else(String::new, |p| p.display().to_string());
    if cfg!(windows) {
        return folder;
    }
    if let Some(home) = home.and_then(Path::to_str).filter(|h| h.len() > 1)
        && let Some(rest) = folder.strip_prefix(home)
        && (rest.is_empty() || rest.starts_with('/'))
    {
        return format!("~{rest}");
    }
    folder
}

/// The file name of `path`, with its extension.
pub fn name_text(path: &str) -> String {
    Path::new(path).file_name().map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned())
}

/// What a store's clock is: the time now, in UTC.
pub type WallClock = Arc<dyn Fn() -> Timestamp + Send + Sync>;

/// The machine's clock, through `web_time` (which works in the browser too, where this is never asked: the browser keeps no list).
fn system_clock() -> Timestamp {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_secs()).ok().and_then(|s| Timestamp::new(s, i32::try_from(d.subsec_nanos()).unwrap_or(0)).ok()))
        .unwrap_or(Timestamp::UNIX_EPOCH)
}

/// Where a store keeps its list.
#[derive(Debug)]
pub(crate) enum Backend {
    /// No list at all (the `DIACRAFT_NO_PREFS`, an isolated profile; the browser version): nothing is read, recorded or written.
    Off,
    /// A list for the run only (a file that could not be read or moved aside, a file of a newer build, a test).
    Memory,
    /// `recent.toml` in this folder.
    #[cfg(not(target_arch = "wasm32"))]
    Disk(PathBuf),
}

/// What one tick did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentTick {
    /// The list was written in this tick.
    pub saved: bool,
    /// A write failed, in words. Said once until a write succeeds.
    pub failed: Option<String>,
    /// When to tick again so that a change that is waiting is written though no one touches the window.
    pub next_in: Option<Duration>,
}

/// The list and where it is kept: what the window holds. Its public API is small on purpose (builds on it): [`RecentStore::add`],
/// [`RecentStore::recent`], [`RecentStore::favorites`], [`RecentStore::remove`], [`RecentStore::clear`], [`RecentStore::set_favorite`] and [`RecentStore::set_limit`], with
/// [`RecentStore::tick`] and [`RecentStore::flush`] to write and [`RecentStore::reload`] to read what another window wrote.
pub struct RecentStore {
    pub(crate) backend: Backend,
    pub(crate) list: RecentList,
    /// Changes made since the list was last written, merged into the file as it is then.
    pub(crate) pending: Vec<RecentChange>,
    /// The list as it was last read from or written to the file: what the changes that wait are made on ([`RecentStore::bound`]).
    saved: RecentList,
    /// A change asked to be written at once (Remove from list, Clear).
    pub(crate) urgent: bool,
    pub(crate) limit: usize,
    pub(crate) last_write: Option<web_time::Instant>,
    /// The file was written by a newer build: it is never written over.
    pub(crate) newer: bool,
    pub(crate) notes: Vec<String>,
    pub(crate) told_failure: bool,
    clock: WallClock,
    /// The time zone a row's time is told in: the machine's unless a test pins one ([`RecentStore::with_zone`]).
    zone: Option<TimeZone>,
    pub(crate) home: Option<PathBuf>,
}

impl std::fmt::Debug for RecentStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // No path of the list in a debug print.
        f.debug_struct("RecentStore").field("backend", &self.backend_name()).field("entries", &self.list.entries.len()).finish_non_exhaustive()
    }
}

impl Default for RecentStore {
    fn default() -> RecentStore {
        RecentStore::off()
    }
}

impl RecentStore {
    pub(crate) fn with_backend(backend: Backend) -> RecentStore {
        RecentStore {
            backend,
            list: RecentList::default(),
            pending: Vec::new(),
            saved: RecentList::default(),
            urgent: false,
            limit: MAX_RECENT,
            last_write: None,
            newer: false,
            notes: Vec::new(),
            told_failure: false,
            clock: Arc::new(system_clock),
            zone: None,
            home: None,
        }
    }

    /// No list at all: nothing is read, recorded or written (`DIACRAFT_NO_PREFS`, the browser version). What a window without a store has.
    pub fn off() -> RecentStore {
        RecentStore::with_backend(Backend::Off)
    }

    /// A list for the run only: kept in memory and written nowhere. A test's store, and what a file that cannot be read leaves.
    pub fn in_memory() -> RecentStore {
        RecentStore::with_backend(Backend::Memory)
    }

    /// The store with `clock` for the time an entry is recorded at, and for the labels' "now" (a test pins it).
    #[must_use]
    pub fn with_clock(mut self, clock: WallClock) -> RecentStore {
        self.clock = clock;
        self
    }

    /// The store with `zone` as the time zone a row's time is told in, in place of the machine's (a test pins one, so that its labels do not depend on the machine).
    #[must_use]
    pub fn with_zone(mut self, zone: TimeZone) -> RecentStore {
        self.zone = Some(zone);
        self
    }

    /// The time zone a row's time is told in: the one a test pinned, else the machine's (UTC where the machine says none, and in the browser, which keeps no list).
    pub fn zone(&self) -> TimeZone {
        self.zone.clone().unwrap_or_else(TimeZone::system)
    }

    /// The store with `home` as the folder a row writes as `~`.
    #[must_use]
    pub fn with_home(mut self, home: Option<PathBuf>) -> RecentStore {
        self.home = home;
        self
    }

    fn backend_name(&self) -> &'static str {
        match self.backend {
            Backend::Off => "off",
            Backend::Memory => "memory",
            #[cfg(not(target_arch = "wasm32"))]
            Backend::Disk(_) => "disk",
        }
    }

    /// Whether the store keeps a list at all.
    pub fn is_on(&self) -> bool {
        !matches!(self.backend, Backend::Off)
    }

    /// Whether the list is kept between runs: a file it may write.
    pub fn is_persistent(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if let Backend::Disk(_) = self.backend {
            return !self.newer;
        }
        false
    }

    /// Whether the list's file was written by a newer build: it is read as far as this one understands it and never written over, and the list lives for the run.
    pub fn is_newer(&self) -> bool {
        self.newer
    }

    /// The folder `recent.toml` is in, when the list is kept in one. It names the person's state folder, never a drawing.
    pub fn dir(&self) -> Option<&Path> {
        match &self.backend {
            #[cfg(not(target_arch = "wasm32"))]
            Backend::Disk(dir) => Some(dir),
            _ => None,
        }
    }

    /// The time now, by the store's clock: what an entry is recorded at and what a row's label is told against.
    pub fn now(&self) -> Timestamp {
        (self.clock)()
    }

    /// The folder a row writes as `~`.
    pub fn home(&self) -> Option<&Path> {
        self.home.as_deref()
    }

    /// The list as it is now (with the changes not written yet).
    pub fn list(&self) -> &RecentList {
        &self.list
    }

    /// The recent entries the list keeps, newest first: up to [`MAX_RECENT`], whatever [`RecentStore::limit`] says (the window shows the first `limit`).
    pub fn recent(&self) -> impl Iterator<Item = &RecentEntry> {
        self.list.recent()
    }

    /// The recent entries that show, newest first: the first [`RecentStore::limit`] of them (0 shows none and keeps them all).
    pub fn shown(&self) -> impl Iterator<Item = &RecentEntry> {
        self.list.recent().take(self.limit)
    }

    /// The favourites, by file name.
    pub fn favorites(&self) -> impl Iterator<Item = &RecentEntry> {
        self.list.favorites()
    }

    /// How many entries the list has, recent ones and favourites: what `window.state` says instead of the paths.
    pub fn count(&self) -> usize {
        self.list.entries.len()
    }

    /// The number of recent rows that show: [`MAX_RECENT`] until a later change option sets another. It keeps every entry.
    pub fn limit(&self) -> usize {
        self.limit
    }

    fn change(&mut self, change: RecentChange, urgent: bool) -> Result<(), RecentError> {
        if !self.is_on() {
            return Err(RecentError::Off);
        }
        if self.pending.is_empty() {
            self.saved = self.list.clone();
        }
        self.list.apply(&change);
        self.queue(change);
        self.urgent |= urgent;
        Ok(())
    }

    /// Puts `change` after those that wait to be written. A change that `change` makes void goes ([`voids`]), unless what was made since depends on it ([`needed`]): so the
    /// changes, made on the file later, give the list the window shows now. Two openings of one drawing in a row are one change. At most [`MAX_PENDING`] wait
    /// ([`RecentStore::bound`]).
    fn queue(&mut self, change: RecentChange) {
        if let RecentChange::Favorite { path, on, .. } = &change {
            // The last word that waits on the drawing's favourite says the same: this one changes nothing.
            let last = self.pending.iter().rev().find(|c| {
                matches!(c, RecentChange::Favorite { .. } | RecentChange::Remove { .. }) && c.path().is_some_and(|p| same_path(p, path, FOLD_CASE))
            });
            if matches!(last, Some(RecentChange::Favorite { on: held, .. }) if held == on) {
                return;
            }
        }
        // Openings of one drawing in a row: the second takes the first's place. Nothing was done between them, so the row the first pushed off a full list is
        // the row the second pushes off too.
        if let RecentChange::Add { path, .. } = &change
            && matches!(self.pending.last(), Some(RecentChange::Add { path: held, .. }) if same_path(held, path, FOLD_CASE))
        {
            self.pending.pop();
        }
        self.drop_void(&change);
        self.pending.push(change);
        self.bound();
    }

    /// Lets go of each change that waits and that `later` makes void ([`voids`]), unless what was made after it depends on it ([`needed`]).
    fn drop_void(&mut self, later: &RecentChange) {
        let (mut cleared, mut marked, mut opened) = (false, false, false);
        let mut i = self.pending.len();
        while i > 0 {
            i -= 1;
            let Some(earlier) = self.pending.get(i) else { continue };
            if voids(later, earlier) && !needed(earlier, later, cleared, marked, opened) {
                self.pending.remove(i);
                continue;
            }
            cleared |= matches!(earlier, RecentChange::Clear);
            // A mark of the drawing `later` is about does not count: the place it takes is the one that drawing had.
            marked |=
                matches!(earlier, RecentChange::Favorite { path, on: true, .. } if !later.path().is_some_and(|p| same_path(p, path, FOLD_CASE)));
            opened |= matches!(earlier, RecentChange::Add { .. });
        }
    }

    /// Keeps at most [`MAX_PENDING`] changes waiting, so that writes that keep failing cost no more. What goes first is what waits for a drawing that was on the list neither
    /// when it was last read or written nor now (the file holds nothing for those changes to undo); then the oldest openings, which the list of [`MAX_RECENT`] would have
    /// dropped; then the oldest words on favourites; then a Clear that a later one repeats. A removal of a drawing that the file holds goes last: without it the drawing
    /// would come back.
    fn bound(&mut self) {
        if self.pending.len() <= MAX_PENDING {
            return;
        }
        let (saved, list) = (&self.saved, &self.list);
        self.pending.retain(|c| c.path().is_none_or(|p| saved.find(p).is_some() || list.find(p).is_some()));
        while self.pending.len() > MAX_PENDING {
            let mut clears = self.pending.iter().enumerate().filter(|(_, c)| matches!(c, RecentChange::Clear)).map(|(i, _)| i);
            let repeated_clear = clears.next().filter(|_| clears.next().is_some());
            let at = self
                .pending
                .iter()
                .position(|c| matches!(c, RecentChange::Add { .. }))
                .or_else(|| self.pending.iter().position(|c| matches!(c, RecentChange::Favorite { .. })))
                .or(repeated_clear)
                .unwrap_or(0);
            self.pending.remove(at);
        }
    }

    /// Records that the drawing at `path` was opened or saved now: it comes to the top of the recent list, once. A path that is not valid UTF-8 or
    /// cannot be an entry is not recorded: the file stays openable from the dialog. Written within a second, by [`RecentStore::tick`].
    pub fn add(&mut self, path: &Path) -> Result<(), RecentError> {
        if !self.is_on() {
            return Err(RecentError::Off);
        }
        let text = path.to_str().ok_or(RecentError::BadPath("it is not text (UTF-8)"))?;
        if let Some(why) = path_problem(text) {
            return Err(RecentError::BadPath(why));
        }
        let at = self.now();
        self.change(RecentChange::Add { path: text.to_owned(), at }, false)
    }

    /// Remove from list: the entry of `path` goes from Recent and Favorites, and the list is written at once. The file is not touched. Whether there was one.
    pub fn remove(&mut self, path: &str) -> Result<bool, RecentError> {
        let was = self.list.find(path).is_some();
        self.change(RecentChange::Remove { path: path.to_owned() }, true)?;
        Ok(was)
    }

    /// Clear non-favorite items: every entry that is not a favourite goes, and the list is written at once. How many went.
    pub fn clear(&mut self) -> Result<usize, RecentError> {
        let before = self.list.entries.len();
        self.change(RecentChange::Clear, true)?;
        Ok(before.saturating_sub(self.list.entries.len()))
    }

    /// Add to Favorites (`on`) or Remove from Favorites. Refused past [`MAX_FAVORITES`]. Whether it changed anything.
    pub fn set_favorite(&mut self, path: &str, on: bool) -> Result<bool, RecentError> {
        if !self.is_on() {
            return Err(RecentError::Off);
        }
        if on && self.list.favorites_full(path) {
            return Err(RecentError::FavoritesFull);
        }
        if on && let Some(why) = path_problem(path) {
            return Err(RecentError::BadPath(why));
        }
        let was = self.list.find(path).is_some_and(|e| e.favorite);
        let at = self.now();
        self.change(RecentChange::Favorite { path: path.to_owned(), on, at }, false)?;
        Ok(was != on)
    }

    /// Sets the number of recent rows that show, at most [`MAX_RECENT`]: the list keeps every entry, and nothing is written. 0 shows none.
    pub fn set_limit(&mut self, n: usize) {
        self.limit = n.min(MAX_RECENT);
    }

    /// What happened that the person should be told, once: a file moved aside, entries dropped, a write that failed. Takes it. No note names a path of the list.
    pub fn take_notes(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notes)
    }

    /// Writes what has waited its second, or what asked to be written at once. Call it every frame, and again after [`RecentTick::next_in`].
    pub fn tick(&mut self) -> RecentTick {
        if self.pending.is_empty() {
            return RecentTick::default();
        }
        if !self.is_persistent() {
            // Memory, or a file of a newer build: the list lives for the run.
            self.pending.clear();
            self.urgent = false;
            return RecentTick::default();
        }
        let now = web_time::Instant::now();
        if !self.urgent
            && let Some(last) = self.last_write
        {
            let since = now.saturating_duration_since(last);
            if since < WRITE_EVERY {
                return RecentTick { next_in: Some(WRITE_EVERY.saturating_sub(since)), ..RecentTick::default() };
            }
        }
        let mut tick = match self.write() {
            Ok(()) => RecentTick { saved: true, ..RecentTick::default() },
            Err(why) => {
                // A write asked for at once that failed is tried again after the second a write waits, not on every frame: each try waits for the lock.
                self.urgent = false;
                RecentTick { failed: Some(why), next_in: Some(WRITE_EVERY), ..RecentTick::default() }
            }
        };
        self.last_write = Some(now);
        if tick.saved {
            self.told_failure = false;
        }
        if tick.failed.is_some() && std::mem::replace(&mut self.told_failure, true) {
            tick.failed = None;
        }
        tick
    }

    /// Writes what is waiting now, whatever the second says. Call it when the window closes.
    pub fn flush(&mut self) -> Result<(), String> {
        if self.pending.is_empty() {
            return Ok(());
        }
        if !self.is_persistent() {
            self.pending.clear();
            self.urgent = false;
            return Ok(());
        }
        self.last_write = Some(web_time::Instant::now());
        self.write()
    }

    /// Reads the file again, with the changes not yet written on top: what another window added since shows. The window calls it when the File view opens. A store
    /// with no file keeps its list.
    pub fn reload(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Backend::Disk(dir) = &self.backend {
            let dir = dir.clone();
            let read = crate::recent_disk::read(&dir);
            if let Some(note) = read.note {
                self.notes.push(note);
            }
            let Some(mut list) = read.list else { return };
            self.saved = list.clone();
            for change in &self.pending {
                list.apply(change);
            }
            self.list = list;
        }
    }

    /// Merges what is waiting into the file under its lock, and writes it whole.
    fn write(&mut self) -> Result<(), String> {
        match &self.backend {
            #[cfg(not(target_arch = "wasm32"))]
            Backend::Disk(dir) => {
                let dir = dir.clone();
                let written = crate::recent_disk::write_merged(&dir, &self.pending)?;
                if let Some(note) = written.note {
                    self.notes.push(note);
                }
                if written.refused > 0 {
                    self.notes.push(RecentError::FavoritesFull.to_string());
                }
                if written.newer {
                    // Another build wrote a newer file meanwhile: it is not written over, and the list lives for the run.
                    self.newer = true;
                    self.notes.push(crate::recent_disk::newer_note());
                } else {
                    self.list = written.list;
                }
                self.pending.clear();
                self.urgent = false;
                Ok(())
            }
            _ => {
                self.pending.clear();
                self.urgent = false;
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;

    fn at(s: &str) -> Timestamp {
        s.parse().unwrap()
    }

    #[test]
    fn the_label_is_the_time_today_yesterday_and_the_date_before() {
        let now = at("2026-11-29T15:00:00Z");
        let utc = TimeZone::UTC;
        assert_eq!(when_text(at("2026-11-29T09:05:00Z"), now, &utc), "09:05");
        assert_eq!(when_text(at("2026-11-28T23:59:00Z"), now, &utc), "Yesterday");
        assert_eq!(when_text(at("2026-11-27T10:00:00Z"), now, &utc), "2026-11-27");
        // A time in the future shows its date.
        assert_eq!(when_text(at("2027-01-02T10:00:00Z"), now, &utc), "2027-01-02");
        // An offset moves the day: 23:30 UTC is the next day at UTC+1.
        let plus_one = TimeZone::fixed(jiff::tz::Offset::from_seconds(3_600).unwrap());
        assert_eq!(when_text(at("2026-11-28T23:30:00Z"), now, &plus_one), "00:30");
        // Local time across a change of summer time: a time of July is told with July's offset, though now is November.
        let europe = TimeZone::posix("CET-1CEST,J87/2,J304/3").unwrap();
        assert_eq!(when_text(at("2026-07-01T22:30:00Z"), now, &europe), "2026-07-02", "July is +2, so 22:30 UTC is past midnight");
        assert_eq!(when_text(at("2026-11-29T09:05:00Z"), now, &europe), "10:05", "November is +1");
    }

    #[test]
    fn a_folder_under_home_starts_with_a_tilde_on_unix() {
        if cfg!(windows) {
            return;
        }
        let home = Path::new("/home/someone");
        assert_eq!(folder_text("/home/someone/Plans/a.vsdx", Some(home)), "~/Plans");
        assert_eq!(folder_text("/home/someone/a.vsdx", Some(home)), "~");
        assert_eq!(folder_text("/home/someoneelse/a.vsdx", Some(home)), "/home/someoneelse");
        assert_eq!(folder_text("/srv/a.vsdx", None), "/srv");
        assert_eq!(name_text("/srv/a.vsdx"), "a.vsdx");
    }

    /// While writes fail, the changes that wait stay few: a drawing opened again at once takes its change's place, and past a bound the oldest openings are let go (CodeRabbit s5-11 #7).
    #[test]
    fn the_changes_waiting_to_be_written_are_merged_by_path_and_bounded() {
        let mut store = RecentStore::with_backend(Backend::Disk(PathBuf::from("/nowhere/diacraft-never-written")));
        let a = if cfg!(windows) { "C:\\plans\\a.vsdx" } else { "/plans/a.vsdx" };
        for _ in 0..10 {
            store.add(Path::new(a)).unwrap();
        }
        assert_eq!(store.pending.len(), 1, "ten openings of one drawing are one change");
        store.set_favorite(a, true).unwrap();
        store.set_favorite(a, false).unwrap();
        store.set_favorite(a, true).unwrap();
        assert_eq!(store.pending.len(), 2, "and the last word on its favourite is one more");
        let root = if cfg!(windows) { "C:\\plans\\" } else { "/plans/" };
        for n in 0..1_000 {
            store.add(Path::new(&format!("{root}{n}.vsdx"))).unwrap();
        }
        assert!(store.pending.len() <= MAX_PENDING, "{}", store.pending.len());
        // What waits still makes the list the window shows: the newest openings and the favourite.
        let mut merged = RecentList::default();
        for change in &store.pending {
            merged.apply(change);
        }
        assert_eq!(merged.recent().map(|e| &e.path).collect::<Vec<_>>(), store.recent().map(|e| &e.path).collect::<Vec<_>>());
        assert_eq!(merged.favorites().map(|e| &e.path).collect::<Vec<_>>(), [a]);
        // A removal lets go of the word on the drawing's favourite, and keeps its opening: only the opening can have pushed a row off a full list.
        store.remove(a).unwrap();
        assert!(!store.pending.iter().any(|c| matches!(c, RecentChange::Favorite { path, .. } if path == a)), "the word on its favourite goes");
        assert!(store.pending.iter().any(|c| matches!(c, RecentChange::Add { path, .. } if path == a)), "the opening stays");
        let mut merged = RecentList::default();
        for change in &store.pending {
            merged.apply(change);
        }
        assert_eq!(shown_of(&merged), shown_of(&store.list));
    }

    #[test]
    fn paths_are_compared_as_text_and_case_is_folded_only_when_asked() {
        assert!(same_path("/a/B.vsdx", "/a/B.vsdx", false));
        assert!(!same_path("/a/B.vsdx", "/a/b.vsdx", false));
        assert!(same_path("/a/B.vsdx", "/a/b.vsdx", true));
    }

    /// An absolute path of a drawing that is nowhere.
    fn plan(name: &str) -> String {
        if cfg!(windows) { format!("C:\\plans\\{name}.vsdx") } else { format!("/plans/{name}.vsdx") }
    }

    /// A store whose file holds `disk` and cannot be written: the changes wait.
    fn failing(disk: &RecentList) -> RecentStore {
        let mut store = RecentStore::with_backend(Backend::Disk(PathBuf::from("/nowhere/diacraft-never-written")));
        store.list = disk.clone();
        store
    }

    /// What a file that holds `disk` holds once the changes that wait in `store` are written to it, as a write merges them.
    fn merged(disk: &RecentList, store: &RecentStore) -> RecentList {
        let mut out = disk.clone();
        for change in &store.pending {
            out.apply(change);
        }
        out
    }

    fn on_disk(changes: impl IntoIterator<Item = RecentChange>) -> RecentList {
        let mut list = RecentList::default();
        for change in changes {
            list.apply(&change);
        }
        list
    }

    fn opened(name: &str) -> RecentChange {
        RecentChange::Add { path: plan(name), at: at("2026-11-29T09:00:00Z") }
    }

    /// While writes fail, drawings opened and removed again must not push a removal out of what waits: the drawing removed would come back to the file.
    #[test]
    fn a_removal_is_not_lost_when_more_changes_wait_than_the_bound() {
        let disk = on_disk([opened("a")]);
        let mut store = failing(&disk);
        store.remove(&plan("a")).unwrap();
        for n in 0..300 {
            let other = plan(&n.to_string());
            store.add(Path::new(&other)).unwrap();
            store.remove(&other).unwrap();
        }
        assert!(store.pending.len() <= MAX_PENDING, "{}", store.pending.len());
        assert!(store.list.entries().is_empty(), "the window shows no row");
        assert_eq!(merged(&disk, &store), store.list, "and the file takes the removal of the first drawing");
    }

    /// A Clear before a favourite was marked takes the drawing off Recent, and the mark brings it back as a favourite alone: a later Clear does not make the first void.
    #[test]
    fn a_clear_before_a_mark_waits_beside_the_clear_after_it() {
        let disk = RecentList::default();
        let mut store = failing(&disk);
        store.add(Path::new(&plan("a"))).unwrap();
        store.clear().unwrap();
        store.set_favorite(&plan("a"), true).unwrap();
        store.clear().unwrap();
        assert_eq!(store.recent().count(), 0, "the window shows it under Favorites alone");
        assert_eq!(merged(&disk, &store), store.list);
    }

    /// A Clear keeps the favourites of its moment: the mark made before it cannot be let go when the drawing is unmarked after it.
    #[test]
    fn a_mark_before_a_clear_waits_beside_the_unmark_after_it() {
        let disk = on_disk([opened("a")]);
        let mut store = failing(&disk);
        store.set_favorite(&plan("a"), true).unwrap();
        store.clear().unwrap();
        store.set_favorite(&plan("a"), false).unwrap();
        assert_eq!(store.recent().count(), 1, "the window keeps the row under Recent");
        assert_eq!(merged(&disk, &store), store.list);
        // Marked again, though the first mark still waits with the same word.
        store.set_favorite(&plan("a"), true).unwrap();
        assert_eq!(store.favorites().count(), 1);
        let written = merged(&disk, &store);
        assert_eq!(written.favorites().count(), 1);
        assert_eq!(written.recent().count(), 1);
    }

    /// An unmark frees a place on a full list of favourites, which a later mark takes: removing the unmarked drawing does not let the unmark go.
    #[test]
    fn an_unmark_waits_while_a_later_mark_takes_the_place_it_freed() {
        let disk =
            on_disk((0..MAX_FAVORITES).map(|n| RecentChange::Favorite { path: plan(&n.to_string()), on: true, at: at("2026-11-29T09:00:00Z") }));
        let mut store = failing(&disk);
        store.set_favorite(&plan("0"), false).unwrap();
        store.set_favorite(&plan("b"), true).unwrap();
        store.remove(&plan("0")).unwrap();
        assert!(store.favorites().any(|e| e.path == plan("b")), "the window shows the new favourite");
        assert_eq!(merged(&disk, &store), store.list);
    }

    /// What a person does to one of a few drawings, two of them favourites of the file.
    #[derive(Clone, Copy, Debug)]
    enum Done {
        Open(u8),
        Remove(u8),
        Clear,
        Mark(u8),
        Unmark(u8),
    }

    fn done() -> impl proptest::strategy::Strategy<Value = Done> {
        use proptest::prelude::*;
        let drawing = 0_u8..6;
        prop_oneof![
            drawing.clone().prop_map(Done::Open),
            drawing.clone().prop_map(Done::Remove),
            Just(Done::Clear),
            drawing.clone().prop_map(Done::Mark),
            drawing.prop_map(Done::Unmark),
        ]
    }

    /// The drawings the steps are about: four of their own and two of the fillers a nearly full list of favourites holds.
    fn drawing(n: u8) -> String {
        if n < 4 { plan(&format!("drawing{n}")) } else { plan(&format!("filler{}", n - 4)) }
    }

    fn act(store: &mut RecentStore, step: Done) {
        // A mark past the cap is refused, and a refused mark is not queued.
        match step {
            Done::Open(n) => store.add(Path::new(&drawing(n))).unwrap(),
            Done::Remove(n) => {
                store.remove(&drawing(n)).unwrap();
            }
            Done::Clear => {
                store.clear().unwrap();
            }
            Done::Mark(n) => {
                let _ = store.set_favorite(&drawing(n), true);
            }
            Done::Unmark(n) => {
                store.set_favorite(&drawing(n), false).unwrap();
            }
        }
    }

    /// What the window shows of a list: each drawing's two places, and the order of the recent rows.
    fn shown_of(list: &RecentList) -> (Vec<(String, bool, bool)>, Vec<String>) {
        let mut rows: Vec<(String, bool, bool)> = list.entries().iter().map(|e| (e.path.clone(), e.recent, e.favorite)).collect();
        rows.sort();
        (rows, list.recent().map(|e| e.path.clone()).collect())
    }

    /// A clock that starts at `from` and moves a second at each look, so that no two changes have one time.
    fn seconds(from: i64) -> WallClock {
        let ticks = std::sync::atomic::AtomicI64::new(from);
        Arc::new(move || Timestamp::from_second(ticks.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).unwrap())
    }

    /// The case the property below minimised. The first removal freed a place on the list, the opening after it filled that place, and the second
    /// removal found the drawing gone: letting the first removal go makes the opening push a row off the list that the window kept.
    #[test]
    fn a_removal_between_two_openings_waits_for_the_row_the_second_opening_would_push_off() {
        let mut full = on_disk((0..49).map(|n| RecentChange::Add { path: plan(&format!("recent{n}")), at: at("2026-11-29T08:00:00Z") }));
        for change in (0..2).map(|n| RecentChange::Favorite { path: plan(&format!("filler{n}")), on: true, at: at("2026-11-29T09:00:00Z") }) {
            full.apply(&change);
        }
        let writer = failing(&full).with_clock(seconds(1_800_000_000));
        let disk = writer.list.clone();
        let mut store = failing(&disk).with_clock(seconds(1_900_000_000));
        for step in [Done::Open(1), Done::Remove(1), Done::Open(0), Done::Remove(1)] {
            act(&mut store, step);
        }
        assert_eq!(shown_of(&merged(&disk, &store)), shown_of(&store.list), "{} wait", store.pending.len());
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig { cases: 2_048, ..proptest::prelude::ProptestConfig::default() })]

        /// While writes fail, whatever a person does, the changes that wait, made on the file's list, give the list the window shows.
        #[test]
        fn what_waits_makes_the_list_the_window_shows(
            fillers in proptest::sample::select(vec![2_usize, 97, 98, 99, MAX_FAVORITES]),
            recent in proptest::sample::select(vec![0_usize, 1, MAX_RECENT - 1, MAX_RECENT, MAX_RECENT + 1]),
            before in proptest::collection::vec(done(), 0..8),
            steps in proptest::collection::vec(done(), 0..24),
        ) {
            let mut full = on_disk((0..recent).map(|n| RecentChange::Add { path: plan(&format!("recent{n}")), at: at("2026-11-29T08:00:00Z") }));
            for change in (0..fillers).map(|n| RecentChange::Favorite { path: plan(&format!("filler{n}")), on: true, at: at("2026-11-29T09:00:00Z") }) {
                full.apply(&change);
            }
            let mut writer = failing(&full).with_clock(seconds(1_800_000_000));
            before.into_iter().for_each(|step| act(&mut writer, step));
            let disk = writer.list.clone();
            let mut store = failing(&disk).with_clock(seconds(1_900_000_000));
            steps.iter().for_each(|step| act(&mut store, *step));
            proptest::prop_assert_eq!(shown_of(&merged(&disk, &store)), shown_of(&store.list), "{} wait after {:?}", store.pending.len(), steps);
        }
    }
}
