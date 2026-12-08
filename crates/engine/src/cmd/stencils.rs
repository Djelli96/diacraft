//! Stencil files: open one, close one, and ask a master for its icon. `stencil.list` and `shape.drop` are in `shape.rs`.
//!
//! **A stencil is read like a drawing** (`file.open`): the path goes through `file::read_file_stamped` (a folder, a device and a pipe are
//! refused before a byte is read, a pipe swapped in later is opened without waiting and refused, a file past the cap is refused from its size
//! and from the bytes that came), then `diacraft_vsdx::read` with its default limits. A link is read through to the file it leads to, as
//! `file.open` reads it (gaps A2: with the automation roots in force the path must lie in a read root, `file_access`, and with none a program names any path the user can read; unlike a
//! save, a read changes nothing on the disk). **Macros never run**: a `.vssm`'s project is a part the reader does not take, and nothing here
//! looks at one. Nothing in an error holds the path.
//!
//! What a stencil is kept as, and what it answers, is `stencil/opened.rs`.

use std::path::Path;
use std::sync::Arc;

use diacraft_vsdx::{Kind, check_extension};
use serde_json::{Value, json};

use super::file::{load_for_read, read_package};
use super::params::optional_whole;
use super::{CommandSpec, always, has_document, optional_text, required_text};
use crate::Session;
use crate::error::{Result, bad, cannot_open, failed, shown};
use crate::memory::Reservation;
use crate::nativefile;
use crate::stencil::quick::{self, Held, View};
use crate::stencil::{self, IconError, MAX_OPEN_ITEMS, MAX_OPEN_MEDIA_BYTES, MAX_OPEN_STENCILS, MAX_OPEN_XML_BYTES, ModelCost, OpenedStencil};
use crate::undo_label;

/// The most warnings an open reports one by one; the report counts the rest.
const WARNINGS_SHOWN: usize = 20;

/// The longest path a command takes, in bytes: no system names a longer one.
const MAX_PATH_BYTES: usize = 4_096;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "stencil.open",
            "Open Stencil",
            ["Home", "Shapes", "More Shapes"],
            None,
            "path: the stencil file to open (.diacraft-stencil, .vssx or .vssm), and not a drawing or a template; \
             id: text, the id of a built-in stencil to open, one of the stable ids stencil.list gives (`available` lists those not open, such as uml-class or network, and `stencils` the open ones, such as flowchart, which answer already_open), and give path or id and not both",
            always,
            open
        ),
        cmd!(
            "stencil.close",
            "Close Stencil",
            ["Home", "Shapes", "More Shapes"],
            None,
            "id: text, the id of an open stencil (see stencil.list), a built-in one or a stencil file: it leaves the list, and stencil.open {id} opens a built-in one again",
            always,
            close
        ),
        cmd!(
            query "stencil.search",
            "Search for Shapes",
            ["Home", "Shapes", "More Shapes"],
            None,
            "text: text, the words to look for, at most 256 characters and 16 different words of at most 64 characters (a word is a run of letters and digits and case does not matter), \
             and a word matches a whole word of a master's name or of its search words (a stencil file's `ShapeKeywords`) and never a part of one: every built-in stencil, open or not, \
             and every open stencil file is searched, a master that is hidden is not found, at most 100,000 masters and 16 MiB of names and search words are read (the answer's \
             `complete` says whether the search reached the end) and at most 500 masters are listed (`matches` counts them all); \
             mode: text, optional, `all` (the default: a master must have every word, AND) or `any` (one word is enough, OR); \
             page: whole number, optional, a page of the open drawing whose units size a built-in master that has a US and a metric size, as stencil.list",
            always,
            search
        ),
        cmd!(
            query "stencil.quick",
            "Quick Shapes",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, the id of a stencil in stencil.list, and `quick` or nothing for the Quick Shapes stencil, which gathers the groups of every open stencil; \
             page: whole number, optional, a page of the open drawing whose units size a built-in master that has a US and a metric size, as stencil.list",
            always,
            quick
        ),
        cmd!(
            "stencil.add_quick",
            "Add to Quick Shapes",
            ["Home", "Shapes"],
            None,
            "stencil: text, the id of a stencil in stencil.list, built in or opened from a file; master: text or whole number, the master's id or its name in that stencil; \
             at: whole number, optional, the place in the stencil's Quick Shapes from 0 (the end when it is left out, and a master that is there already is moved to it)",
            has_document,
            add_quick
        ),
        cmd!(
            "stencil.remove_quick",
            "Remove from Quick Shapes",
            ["Home", "Shapes"],
            None,
            "stencil: text, the id of a stencil in stencil.list; master: text or whole number, the master's id or its name in that stencil, which goes below the divider again",
            has_document,
            remove_quick
        ),
        cmd!(
            "stencil.reset",
            "Reset Stencil",
            ["Home", "Shapes"],
            None,
            "stencil: text, the id of a stencil in stencil.list: its Quick Shapes are the stencil's own again",
            has_document,
            reset_stencil
        ),
        cmd!(
            query "stencil.icon",
            "Master Icon",
            [],
            None,
            "stencil: text, the id of an opened stencil; master: the master's id (a whole number or its text) or its name",
            always,
            icon
        ),
    ]
}

/// The units a listing of masters answers for: those of the page `page` names, which must be a page of the open drawing, else those of the drawing's own page, and with no
/// drawing those of the system's measurement region, as a new blank drawing and the window's tile figures have them.
pub(super) fn listing_units(s: &Session, p: &Value, cmd: &str) -> Result<stencil::Units> {
    let Some(page) = optional_whole(p, "page", cmd)? else {
        return Ok(s.document().map_or_else(crate::template::system_units, |doc| stencil::Units::of_drawing(Some(doc))));
    };
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    if doc.page(page).is_none() {
        return Err(bad(cmd, format!("there is no page {page}")));
    }
    Ok(stencil::Units::of_page(doc, page))
}

/// Sizes the built-in masters of the entries under `key` of `answer` for `units`: the entries that are a built-in stencil's (`builtin` true), a file's masters being its own.
pub(super) fn resize_builtin(answer: &mut Value, key: &str, units: stencil::Units) {
    let Some(groups) = answer.get_mut(key).and_then(Value::as_array_mut) else { return };
    for group in groups {
        if group.get("builtin") == Some(&Value::Bool(true)) {
            resize_masters(group.get_mut("masters"), units);
        }
    }
}

/// Sizes the built-in masters of a list of masters for `units`; a master of a stencil file names its stencil, and is left as it is.
fn resize_masters(masters: Option<&mut Value>, units: stencil::Units) {
    let Some(masters) = masters.and_then(Value::as_array_mut) else { return };
    for master in masters.iter_mut().filter(|m| m.get("stencil").is_none()) {
        stencil::size_for(master, units);
    }
}

/// The master a command names: `master` as text, or as a whole number (its `ID`).
pub(super) fn master_key(p: &Value, cmd: &str) -> Result<String> {
    match p.get("master") {
        None | Some(Value::Null) => Err(bad(cmd, "missing `master`")),
        Some(Value::String(text)) => Ok(text.clone()),
        Some(Value::Number(n)) if n.is_u64() => Ok(n.to_string()),
        Some(_) => Err(bad(cmd, "`master` must be text (an id or a name) or a whole number (an id)")),
    }
}

/// Reads the stencil file at `path` and adds it to the opened stencils → `{id, name, already_open, masters, masters_total, file: {variant, bytes,
/// warnings: [..first 20..], warning_count, skipped_count}}`; `masters` is as `stencil.list` has them. **The same file opened again is the stencil
/// that is open** (`already_open` true, `file` has only its size): it is not read again. A file that is not a stencil (a drawing or a template, by
/// its content type and not its name), that is damaged or past a limit of the reader, or that cannot be read, is refused in words that hold no
/// text of the file, and nothing is changed.
fn open(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.open";
    let text = match (optional_text(p, "path", ID)?, optional_text(p, "id", ID)?) {
        (Some(_), Some(_)) => return Err(bad(ID, "give `path` (a stencil file) or `id` (a built-in stencil), not both")),
        (None, Some(id)) => return open_builtin(s, id),
        (Some(path), None) => path,
        (None, None) => return Err(bad(ID, "missing `path` (a stencil file to open) or `id` (a built-in stencil to open)")),
    };
    if text.len() > MAX_PATH_BYTES {
        return Err(bad(ID, format!("`path` is longer than {MAX_PATH_BYTES} bytes")));
    }
    let path = Path::new(text);
    // The file a link leads to names the stencil: the same file by two names is one stencil. A path that leads nowhere is read below and refused there.
    // A file in memory (the browser's) has one name, which is its place in the store.
    let canonical = if crate::memfs::active() { Some(path.to_path_buf()) } else { std::fs::canonicalize(path).ok() };
    if let Some(found) = canonical.as_deref().and_then(|c| s.stencils().of_file(c)) {
        return Ok(answer(found, true, json!({ "bytes": found.file_bytes() })));
    }
    refuse_if_full(s)?;
    // The room for the file is taken before it is loaded, a slice beside the read that runs and no wait: a file the room cannot hold is refused from its size.
    // (The file is kept whole, a `Loaded` that drops its bytes before its room: the room is given back only once the file is out of memory.)
    let loaded = load_for_read(s, ID, path, crate::memory::reserve_read_brief)?;
    let size = u64::try_from(loaded.bytes.len()).unwrap_or(u64::MAX);
    // The file's own bytes decide, and a `.diacraft` file first (the design's 1.2). The read holds what is left of the process's budget while it runs, and the stencil makes its own
    // hold: the reservation is kept until it has (`loaded.room`, dropped when this ends), for either reader.
    let read = if diacraft_native::sniff(&loaded.bytes).is_some() {
        read_native_stencil(s, &loaded.bytes, path, &loaded.room)?
    } else if diacraft_mxfile::sniff(&loaded.bytes) == Some(diacraft_mxfile::Kind::Library) {
        // A library of shapes of another application's: its shapes are not stencils DiaCraft opens.
        return Err(cannot_open(
            ID,
            crate::error::OpenProblem::NotAPackage,
            "this is a library of shapes, which DiaCraft does not open yet: choose a .diacraft-stencil, .vssx or .vssm file",
        ));
    } else {
        read_vsdx_stencil(s, &loaded.bytes, path, &loaded.room)?
    };
    let ReadStencil { doc, cost, warnings, warning_count, skipped_count, variant, title } = read;
    let stamp = loaded.stamp;
    drop(loaded.bytes);
    if s.stencils().fits(&cost).is_err() {
        return Err(failed(
            ID,
            format!(
                "the open stencils together would hold more than one drawing file may ({} MiB of XML, {} million items and {} MiB of pictures): close one with stencil.close first",
                MAX_OPEN_XML_BYTES / (1024 * 1024),
                MAX_OPEN_ITEMS / 1_000_000,
                MAX_OPEN_MEDIA_BYTES / (1024 * 1024)
            ),
        ));
    }
    let name = path.file_stem().and_then(|n| n.to_str()).map(str::trim).filter(|n| !n.is_empty()).map_or_else(|| "Stencil".to_owned(), shown);
    let id = s.stencils_mut().next_id();
    let stencil = s.stencils_mut().add(OpenedStencil::new(id, name, canonical, size, cost, doc).titled(title).stamped(stamp));
    let file = json!({ "variant": variant, "bytes": size, "warnings": warnings, "warning_count": warning_count, "skipped_count": skipped_count });
    Ok(answer(&stencil, false, file))
}

/// Opens the stencil file at `path` in `s` **as `held`, the model a session already read from that file, where the file still looks as it did then**: the model is
/// shared and the file is not read again, so a file is parsed once for as long as a window holds it, however many drawings the window reads from files. → the answer of `stencil.open`
/// (`file` holds the size only, as for a stencil that is open already).
///
/// The path is looked at as a read looks at it ([`crate::file::file_stamp`]: the automation roots in force are asked, a link is followed, a path that names nothing or no file is refused),
/// and **when it looks as it did (the same size and modified time, and the same file) and the session has room for the stencil, it is taken. In every other case `stencil.open` is run on
/// the path**: a file that changed is read again, and a file that is gone, outside the roots, no stencil now or too big to hold for the room that is left is refused as it is refused there, in
/// the same words.
pub(crate) fn reopen_file(s: &mut Session, path: &str, held: &Arc<OpenedStencil>) -> Result<Value> {
    match unchanged(s, path, held) {
        Some(answer) => Ok(answer),
        None => s.execute("stencil.open", &json!({ "path": path })),
    }
}

/// The answer of taking `held` into `s` for the file at `path` that it was read from, or `None` where it is not to be taken (see [`reopen_file`]).
fn unchanged(s: &mut Session, path: &str, held: &Arc<OpenedStencil>) -> Option<Value> {
    if path.len() > MAX_PATH_BYTES {
        return None;
    }
    let path = Path::new(path);
    let then = held.stamp()?;
    if crate::file::file_stamp(path).ok()? != then {
        return None;
    }
    let canonical = if crate::memfs::active() { path.to_path_buf() } else { std::fs::canonicalize(path).ok()? };
    if !held.is_file(&canonical) || s.stencils().of_file(&canonical).is_some() || !s.stencils_mut().take_file(held) {
        return None;
    }
    Some(answer(held, false, json!({ "bytes": held.file_bytes() })))
}

/// What reading a stencil file gave: the model, what it cost, the reader's warnings (the first [`WARNINGS_SHOWN`]), how many there were, how many parts the reader kept in the file's bytes
/// without modelling them, and the extension of the type the file is.
struct ReadStencil {
    doc: diacraft_doc::Document,
    cost: ModelCost,
    warnings: Vec<String>,
    warning_count: u64,
    skipped_count: u64,
    variant: Option<&'static str>,
    /// The title the file states, which names the stencil (a VSDX stencil's core title; `None` where it states none or an empty one).
    title: Option<String>,
}

/// A VSDX stencil (`.vssx` or `.vssm`): read by the VSDX reader under a brief reservation (a slice beside the read that runs, none waited for), and refused in words when it is a drawing
/// or a template.
fn read_vsdx_stencil(s: &Session, bytes: &[u8], path: &Path, reservation: &Reservation) -> Result<ReadStencil> {
    const ID: &str = "stencil.open";
    stencil::note_model_parse();
    let (doc, report) = read_package(s, ID, bytes, reservation)?;
    match report.variant {
        Some(v) if v.kind == Kind::Stencil => {}
        Some(v) => {
            return Err(failed(
                ID,
                format!(
                    "this is a {}, not a stencil: open it with file.open, or choose a .diacraft-stencil, .vssx or .vssm file",
                    v.kind_word_macros()
                ),
            ));
        }
        None => return Err(failed(ID, "this is not a stencil: choose a .diacraft-stencil, .vssx or .vssm file")),
    }
    // What the model took of the reader's limits, and not the size of the file: a small file may inflate to a very large model (S6).
    let cost = ModelCost::of(&report.stats);
    let mut warnings: Vec<String> = report.warnings.iter().take(WARNINGS_SHOWN).cloned().collect();
    let mut warning_count: u64 = report.warning_counts.values().sum();
    if let Some(extension) = path.extension().and_then(|e| e.to_str())
        && let Some(why) = check_extension(report.variant, extension)
    {
        warnings.insert(0, why);
        warning_count = warning_count.saturating_add(1);
    }
    let skipped_count: u64 = report.skipped_counts.values().sum();
    // The title a stencil's core properties give it is what a window calls it (F1); the file's name where there is none.
    let title = Some(doc.title.trim()).filter(|t| !t.is_empty()).map(shown);
    Ok(ReadStencil { doc, cost, warnings, warning_count, skipped_count, variant: report.variant.map(|v| v.extension()), title })
}

/// A `.diacraft` file: read by `nativefile` **under the same kind of reservation** as a VSDX stencil's (`reserve_read_brief`), and refused in words when it is a drawing or a template.
/// What it cost is what the codec's work says (the bytes that came out of the archive, the events the XML reader read) and what the model holds.
fn read_native_stencil(s: &Session, bytes: &[u8], path: &Path, reading: &Reservation) -> Result<ReadStencil> {
    const ID: &str = "stencil.open";
    stencil::note_model_parse();
    let held = nativefile::open::held_by(s, reading);
    let read = nativefile::read_native(bytes, &nativefile::open::limits_of(reading))
        .map_err(|e| cannot_open(ID, nativefile::open::problem(&e, &held), nativefile::open::refused(&e, &held, reading.beside_reads())))?;
    let kind = read.opened.kind;
    if kind != diacraft_native::Kind::Stencil {
        return Err(failed(
            ID,
            format!("this is a DiaCraft {}, not a stencil: open it with file.open, or choose a .diacraft-stencil, .vssx or .vssm file", kind.word()),
        ));
    }
    let cost = ModelCost { xml_bytes: read.opened.work.inflated, items: read.opened.work.xml_events, media_bytes: 0, memory_bytes: read.model_bytes };
    let mut warnings: Vec<String> = read.warnings.iter().take(WARNINGS_SHOWN).cloned().collect();
    let mut warning_count = u64::try_from(read.warnings.len()).unwrap_or(u64::MAX);
    if let Some(extension) = path.extension().and_then(|e| e.to_str())
        && let Some(why) = nativefile::extension_note(kind, extension)
    {
        warnings.insert(0, why);
        warning_count = warning_count.saturating_add(1);
    }
    let skipped_count = u64::try_from(read.opened.kept_parts).unwrap_or(u64::MAX);
    Ok(ReadStencil { doc: read.doc, cost, warnings, warning_count, skipped_count, variant: Some(nativefile::variant_word(kind)), title: None })
}

/// Opens a built-in stencil that a template (or a person) left out → `{id, name, builtin: true, already_open, masters_total}`; a bundled stencil adds `bundled: true`.
fn open_builtin(s: &mut Session, id: &str) -> Result<Value> {
    const ID: &str = "stencil.open";
    if let Some(row) = stencil::bundled::find(id) {
        let (found, already) = open_bundled(s, row)?;
        let total = found.master_count();
        return Ok(json!({ "id": row.id, "name": row.title, "builtin": true, "bundled": true, "already_open": already, "masters_total": total }));
    }
    let found = stencil::find_stencil(id).ok_or_else(|| bad(ID, format!("no built-in stencil `{}` (see `available` in stencil.list)", shown(id))))?;
    let newly = s.stencils_mut().open_builtin(found.id).unwrap_or(false);
    Ok(json!({ "id": found.id, "name": found.name, "builtin": true, "already_open": !newly, "masters_total": found.shown_masters() }))
}

/// Opens the bundled stencil `row`: the bytes the program holds are read under the same reservation and limits as a file a person opens, and the stencil is named by
/// the row's id and title. → the stencil, and whether it was open already. A bundled file is this program's own data, so a damaged one is a fault of the build: it is refused in
/// words and nothing is opened.
fn open_bundled(s: &mut Session, row: &'static stencil::bundled::Bundled) -> Result<(Arc<OpenedStencil>, bool)> {
    const ID: &str = "stencil.open";
    if let Some(found) = s.stencils().bundled_open(row.id) {
        return Ok((Arc::clone(found), true));
    }
    refuse_if_full(s)?;
    let reservation = crate::memory::reserve_read_brief();
    let file = format!("{}.diacraft-stencil", row.id);
    let read = read_native_stencil(s, row.bytes, Path::new(&file), &reservation)
        .map_err(|e| failed(ID, format!("the stencil `{}` that DiaCraft holds cannot be read, which is a fault of this build: {e}", row.title)))?;
    if s.stencils().fits(&read.cost).is_err() {
        return Err(failed(ID, "the open stencils together would hold more than one drawing file may: close one with stencil.close first"));
    }
    let size = u64::try_from(row.bytes.len()).unwrap_or(u64::MAX);
    let opened = OpenedStencil::new(row.id.to_owned(), row.title.to_owned(), None, size, read.cost, read.doc).into_bundled(row);
    Ok((s.stencils_mut().add_bundled(opened), false))
}

/// Sets the stencils that are open to the ones `ids` names (built-in and bundled ids, in that order): the bundled ones are read first. → what could not be opened, in words, for the
/// caller's warnings; a drawing or a template is not refused for a stencil that cannot be read.
pub(super) fn open_listed(s: &mut Session, ids: &[&str]) -> Vec<String> {
    let mut failed = Vec::new();
    let mut unopened = Vec::new();
    for row in ids.iter().filter_map(|id| stencil::bundled::find(id)) {
        if let Err(e) = open_bundled(s, row) {
            failed.push(format!("the stencil `{}` was not opened: {e}", row.title));
            unopened.push(row.id);
        }
    }
    s.stencils_mut().set_builtins(ids);
    // What could not be opened is kept in the drawing's list at a save.
    s.stencils_mut().note_unopened(&unopened);
    failed
}

/// The drop of a master that stands for a group a rule builds (`shape.drop`): the group is placed at (`x`, `y`) paper inches on `page`, in one undo step, and
/// no shape of the master is placed → `{id, master: null, built, page, width, height}`.
pub(super) fn drop_built(s: &mut Session, group: &'static stencil::BuiltGroup, page: u32, (x, y): (f64, f64)) -> Result<Value> {
    const ID: &str = "shape.drop";
    if s.document().and_then(|doc| doc.page(page)).is_none() {
        return Err(bad(ID, format!("there is no page {page}")));
    }
    let above = s.id_floor(page);
    let k = s.document().map_or(1.0, |doc| crate::draw::units_per_inch(doc, page));
    let made = s.edit(undo_label::DROP_ON_PAGE, |doc| {
        let made = (group.build)(doc, page, (x * k, y * k), k, above).map_err(|p| p.into_engine(ID))?;
        crate::draw::layers::join_active(doc, page, made.id).map_err(|p| p.into_engine(ID))?;
        crate::draw::fit_page(doc, page, &[made.id]).map_err(|p| p.into_engine(ID))?;
        Ok(made)
    })?;
    s.note_id(page, made.highest);
    Ok(json!({ "id": made.id, "master": null, "built": group.id, "page": page, "width": made.width, "height": made.height }))
}

/// Refuses, in words, when no more stencils may be opened.
fn refuse_if_full(s: &Session) -> Result<()> {
    match s.stencils().room_for_one() {
        Ok(()) => Ok(()),
        Err(_) => {
            Err(failed("stencil.open", format!("{MAX_OPEN_STENCILS} stencils are open, and that is the most: close one with stencil.close first")))
        }
    }
}

fn answer(stencil: &OpenedStencil, already_open: bool, file: Value) -> Value {
    let mut v = stencil.to_json();
    if let Some(map) = v.as_object_mut() {
        map.remove("builtin");
        map.insert("already_open".to_owned(), json!(already_open));
        map.insert("file".to_owned(), file);
    }
    v
}

/// Closes the open stencil `id` → `{id, closed: true}`: a stencil file or a built-in stencil. A drawing that took masters from it keeps
/// them, a save of the drawing records the built-in stencils open then, and `stencil.open {id}` opens a built-in one again.
fn close(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.close";
    let id = required_text(p, "id", ID)?;
    let closed = match stencil::named_stencil(id) {
        Some(builtin) => s.stencils_mut().close_builtin(builtin.id),
        None => s.stencils_mut().close(id),
    };
    if !closed {
        return Err(bad(ID, format!("no stencil `{}` is open (see stencil.list)", shown(id))));
    }
    Ok(json!({ "id": id, "closed": true }))
}

/// Searches the stencils for the words of `text` -> `{text, mode, words, matches, listed, truncated, searched, total, complete, results: [{id, name, builtin, open, masters}], notes?}`:
/// `results` has a group for each stencil that holds a match, in the order the stencils are searched (the built-in ones that are open, the other built-in ones, the stencil files),
/// and a master is as `stencil.list` has it, so it drops by its `id` (with `stencil` for a stencil file). A query that is not one (no words, too long, too many words) is refused in
/// words. Nothing is changed, and no document is needed.
fn search(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.search";
    let text = required_text(p, "text", ID)?;
    let all = match optional_text(p, "mode", ID)?.map(str::trim) {
        None | Some("all") => true,
        Some("any") => false,
        Some(_) => return Err(bad(ID, "`mode` must be `all` or `any`")),
    };
    let query = stencil::SearchQuery::parse(text, all).map_err(|problem| bad(ID, problem.words()))?;
    let units = listing_units(s, p, ID)?;
    let outcome = stencil::search_stencils(s.stencils(), &query);
    let mut answer = stencil::search_answer(text, &query, &outcome);
    resize_builtin(&mut answer, "results", units);
    Ok(answer)
}

/// The answer of `stencil.quick` with the built-in masters of its groups and its offer sized for `units`.
fn sized_quick(mut answer: Value, units: stencil::Units) -> Value {
    resize_builtin(&mut answer, "stencils", units);
    resize_masters(answer.get_mut("offer").and_then(|o| o.get_mut("masters")), units);
    answer
}

/// The stencil `p` names as `stencil`, among the built-in stencils and the open files.
fn view_named<'a>(opened: &'a stencil::OpenedStencils, p: &Value, cmd: &str) -> Result<View<'a>> {
    let id = required_text(p, "stencil", cmd)?;
    View::find(opened, id).ok_or_else(|| bad(cmd, format!("no stencil `{}` (see stencil.list)", shown(id))))
}

/// The answer about one stencil's Quick Shapes: `{stencil, name, builtin, customized, masters}`.
fn group_json(view: &View<'_>, held: &Held) -> Value {
    let (items, customized) = view.group(held);
    let masters: Vec<Value> = items.into_iter().map(|i| i.json).collect();
    json!({ "stencil": view.id(), "name": view.name(), "builtin": view.is_builtin(), "customized": customized, "masters": masters })
}

/// The Quick Shapes of the stencils → `{stencils: [{stencil, name, builtin, customized, masters}], offer: {stencil, masters}, readable}`. With `stencil` it is that stencil's group (and its
/// `offer`: the first four masters of the group that the AutoConnect strip may offer, or the stencil's first four that it may where the group has none), and without it, or as `quick`, **the
/// Quick Shapes stencil**: the group of every open stencil in the order the window lists them, and the offer of the first four among them that the strip may offer. A strip may offer no
/// connector, no part of a structure and nothing of a stencil that does not feed it (`stencil/quick.rs`), and where that leaves nothing, `offer` is the first open
/// stencil's that feeds it, and its `stencil` says which. `readable` is false when the drawing holds data that cannot be read, which then shows the stencils' own groups. Works without a
/// drawing (it shows the stencils' own).
fn quick(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.quick";
    let read = Held::of(s.document());
    let readable = read.is_ok();
    let held = read.unwrap_or_default();
    let units = listing_units(s, p, ID)?;
    let opened = s.stencils();
    let which = optional_text(p, "stencil", ID)?.map(str::trim).filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case("quick"));
    let Some(id) = which else {
        let views = View::open(opened);
        let stencils: Vec<Value> = views.iter().map(|v| group_json(v, &held)).collect();
        let gathered: Vec<Value> = quick::offer_gathered(opened, &held).into_iter().map(|(_, item)| item.json).collect();
        // No Quick Shape of an open stencil feeds the strip: the first open stencil that feeds it does.
        let (from, offered) = if gathered.is_empty() {
            quick::first_offer(opened, &held)
                .map_or(("quick".to_owned(), Vec::new()), |(id, items)| (id, items.into_iter().map(|i| i.json).collect()))
        } else {
            ("quick".to_owned(), gathered)
        };
        return Ok(sized_quick(json!({ "stencils": stencils, "offer": { "stencil": from, "masters": offered }, "readable": readable }), units));
    };
    let view = View::find(opened, id).ok_or_else(|| bad(ID, format!("no stencil `{}` (see stencil.list)", shown(id))))?;
    let (from, items) = quick::offer_from(opened, &view, &held);
    let offered: Vec<Value> = items.into_iter().map(|i| i.json).collect();
    Ok(sized_quick(json!({ "stencils": [group_json(&view, &held)], "offer": { "stencil": from, "masters": offered }, "readable": readable }), units))
}

/// What a command that changes a group answers: the group, and whether the drawing changed.
fn changed_group(view: &View<'_>, held: &Held, changed: bool) -> Value {
    let mut v = group_json(view, held);
    if let Some(map) = v.as_object_mut() {
        map.insert("changed".to_owned(), json!(changed));
    }
    v
}

/// Adds a master to the Quick Shapes of a stencil (`at`: its place; a master that is in them is moved there) → the group as `stencil.quick` has it, and `changed`. No undo step: the
/// choice is a setting of the drawing, kept in every format.
fn add_quick(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.add_quick";
    let opened = s.stencils().clone();
    let view = view_named(&opened, p, ID)?;
    let key = master_key(p, ID)?;
    let at = optional_whole(p, "at", ID)?.map(|n| usize::try_from(n).unwrap_or(usize::MAX));
    let master =
        view.resolve(&key).ok_or_else(|| bad(ID, format!("no master `{}` in the stencil `{}` (see stencil.list)", shown(&key), shown(view.id()))))?;
    s.edit_view(ID, |doc| {
        let mut held = Held::of(Some(doc)).map_err(|e| failed(ID, e.words()))?;
        quick::add(&mut held, &view, &master, at).map_err(|e| failed(ID, e.words()))?;
        let changed = held.write(doc).map_err(|e| failed(ID, e.words()))?;
        Ok((changed_group(&view, &held, changed), changed))
    })
}

/// Takes a master out of the Quick Shapes of a stencil (below the divider again) → the group, and `changed` (false for a master that was not in it).
fn remove_quick(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.remove_quick";
    let opened = s.stencils().clone();
    let view = view_named(&opened, p, ID)?;
    let key = master_key(p, ID)?;
    let master =
        view.resolve(&key).ok_or_else(|| bad(ID, format!("no master `{}` in the stencil `{}` (see stencil.list)", shown(&key), shown(view.id()))))?;
    s.edit_view(ID, |doc| {
        let mut held = Held::of(Some(doc)).map_err(|e| failed(ID, e.words()))?;
        quick::remove(&mut held, &view, &master).map_err(|e| failed(ID, e.words()))?;
        let changed = held.write(doc).map_err(|e| failed(ID, e.words()))?;
        Ok((changed_group(&view, &held, changed), changed))
    })
}

/// Reset Stencil: the stencil's Quick Shapes are its own again → the group, and `changed` (false when the drawing had not set them).
fn reset_stencil(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.reset";
    let opened = s.stencils().clone();
    let view = view_named(&opened, p, ID)?;
    s.edit_view(ID, |doc| {
        let mut held = Held::of(Some(doc)).map_err(|e| failed(ID, e.words()))?;
        quick::reset(&mut held, &view);
        let changed = held.write(doc).map_err(|e| failed(ID, e.words()))?;
        Ok((changed_group(&view, &held, changed), changed))
    })
}

/// A master's icon → `{format, bytes, data}`: `format` is `ico`, `png`, `bmp`, `gif`, `jpeg`, `emf`, `wmf` or `unknown`, `bytes` the size of the picture
/// and `data` its base64 text. A master with no icon, and one whose icon is not base64 or is larger than a quarter of a megabyte, is refused in words
/// (`stencil.list` says which masters have one). A window in this process reads the bytes with `OpenedStencil::icon_bytes`.
fn icon(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.icon";
    let sid = required_text(p, "stencil", ID)?;
    let key = master_key(p, ID)?;
    let stencil = s.stencils().get(sid).ok_or_else(|| bad(ID, format!("no stencil `{}` is open (see stencil.list)", shown(sid))))?;
    let entry = stencil.find(&key).ok_or_else(|| bad(ID, format!("no master `{}` in stencil `{}` (see stencil.list)", shown(&key), stencil.id())))?;
    let named = shown(&entry.name);
    match stencil.icon_bytes(entry) {
        Ok((format, bytes)) => {
            let data = stencil.icon_text(entry).unwrap_or_default();
            Ok(json!({ "format": format.word(), "bytes": bytes.len(), "data": data }))
        }
        Err(IconError::None) => Err(failed(ID, format!("master `{named}` has no icon"))),
        Err(IconError::Problem(problem)) => Err(failed(ID, format!("the icon of master `{named}` is {}", problem.words()))),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::stencil::bundled::Bundled;
    use crate::stencil::tree;

    /// A bundled file is this program's own data: a damaged one is a fault of the build, refused in words with nothing opened.
    static DAMAGED: Bundled = Bundled { id: "damaged", title: "Damaged", folder: &tree::MAPS, masters: 1, bytes: b"not a stencil" };

    #[test]
    fn a_damaged_bundled_stencil_is_refused_in_words_and_nothing_is_opened() {
        let mut s = Session::new();
        let refused = open_bundled(&mut s, &DAMAGED).unwrap_err().to_string();
        assert!(refused.contains("Damaged") && refused.contains("fault of this build"), "{refused}");
        assert!(s.stencils().is_empty() && !s.stencils().open_builtins().contains(&"damaged"));
    }
}
