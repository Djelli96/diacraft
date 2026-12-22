//! The engine's integration tests: one binary, each file a module (AGENTS.md: one test binary per crate).
//!
//! Tests may unwrap and panic: a failing assertion is the point of a test.
// Editing fixtures have a fixed US landscape coordinate system. Tests of New execute the command itself.
pub use diacraft_testkit::fixtures::blank_document;

use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

/// Everything a command may change, taken before and after to compare: a command that fails must
/// leave all of it as it was.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub document: Option<Document>,
    pub undo_steps: usize,
    pub redo_steps: usize,
    pub next_undo: Option<String>,
    pub next_redo: Option<String>,
    pub revision: u64,
    pub journal: Vec<(String, Value)>,
    /// The file the document was opened from: its path and its bytes.
    pub source: Option<(std::path::PathBuf, Vec<u8>)>,
}

/// The fixture session of the editing tests: a fixed US landscape page and no file, on **a memory budget of its own** (the tests of this binary run in one process, and a read of one would
/// be charged to the others).
pub fn blank_session() -> Session {
    diacraft_testkit::fixtures::landscape_session_on(diacraft_engine::memory::Budget::private())
}

pub fn snapshot(s: &Session) -> Snapshot {
    let history = s.history();
    Snapshot {
        document: s.document().cloned(),
        undo_steps: history.map_or(0, |h| h.undo_len()),
        redo_steps: history.map_or(0, |h| h.redo_len()),
        next_undo: history.and_then(|h| h.next_undo_label()).map(str::to_owned),
        next_redo: history.and_then(|h| h.next_redo_label()).map(str::to_owned),
        revision: s.revision(),
        journal: s.journal().to_vec(),
        source: s.source().map(|f| (f.path().to_path_buf(), f.bytes().to_vec())),
    }
}

/// The page names of the session's document, in order.
pub fn page_names(s: &Session) -> Vec<String> {
    s.document().map(|d| d.pages.iter().map(|p| p.name.to_string()).collect()).unwrap_or_default()
}

/// Runs a command that must succeed.
pub fn run(s: &mut Session, id: &str, params: Value) -> Value {
    let _legacy = legacy_for(&params);
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// A test of an operation on a known box opts in to a legacy shape by its own id, `legacy.<old id>` (`synthetic::legacy`), read for the call that names it alone: every other id is the
/// shipped one. A test that runs a command itself holds this for the call.
pub fn legacy_for(params: &Value) -> Option<diacraft_engine::stencil::synthetic::Installed> {
    let named = |m: &str| m.starts_with("legacy.") || m.starts_with("Legacy ");
    params["master"].as_str().is_some_and(named).then(diacraft_engine::stencil::synthetic::legacy::install)
}

/// A session with a document of two pages, "Baseline" and "Second", made by two edits, so undo has
/// a step beneath the one a test makes.
pub fn session_with_history() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.rename", json!({"id": 1, "name": "Baseline"}));
    run(&mut s, "page.add", json!({"name": "Second"}));
    s
}

/// The invariants of a session after any call, however hostile: a valid document, a history within
/// its limit and a journal within its bound.
pub fn check_session(s: &Session) -> Result<(), String> {
    if let Some(doc) = s.document() {
        doc.validate().map_err(|e| format!("the document is invalid: {e}"))?;
    }
    if let Some(h) = s.history() {
        if h.undo_len() > h.limit() || h.redo_len() > h.limit() {
            return Err(format!("history holds {} undo and {} redo steps over its limit {}", h.undo_len(), h.redo_len(), h.limit()));
        }
    } else if s.document().is_some() {
        return Err("a document without a history".into());
    }
    if s.journal().len() > diacraft_engine::JOURNAL_LIMIT {
        return Err(format!("the journal shows {} entries", s.journal().len()));
    }
    // What the journal actually holds in memory, not only what `journal()` shows of it.
    let log = s.journal_log();
    if log.held_len() > diacraft_engine::JOURNAL_LIMIT + diacraft_engine::JOURNAL_SLACK {
        return Err(format!("the journal holds {} entries in memory", log.held_len()));
    }
    // Over the byte budget only as a lone newest entry, which is always kept.
    if log.held_bytes() > diacraft_engine::JOURNAL_MAX_BYTES && log.held_len() > 1 {
        return Err(format!("the journal holds {} bytes in {} entries", log.held_bytes(), log.held_len()));
    }
    Ok(())
}

/// The message of a `BadParams` error; any other error fails the test.
pub fn bad_params_msg(e: &EngineError) -> &str {
    match e {
        EngineError::BadParams { msg, .. } => msg,
        other => panic!("expected BadParams, got {other:?}"),
    }
}
