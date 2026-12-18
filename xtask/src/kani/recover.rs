//! The re-run of the harnesses a crate's proof run lost: each one with no result goes in a `cargo kani` of its own.
//!
//! The harnesses of one `cargo kani -j N` share the memory cap of the scope they run in. When the cap kills the solver of one harness it can kill
//! `kani-driver` as well, and the run ends with `No exit code?` and no result for the harnesses that were still running or not yet begun. This module
//! takes the harnesses the run left without a result (from Kani's own list of the crate's harnesses) and proves each one alone at `-j 1`, so that the
//! cap that killed a crowd can only kill that one.

use std::process::Command;

use super::{Report, RunResult, judge, problems_of, prove_command, read_report};

/// What the proof of a crate asks `cargo kani` to do: the `run` of [`prove_crate`] and of `prove_with` answers for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step<'a> {
    /// Every harness of the crate, this many at a time.
    All(usize),
    /// Kani's list of the crate's harnesses.
    List,
    /// One harness, by its whole name, in a `cargo kani` of its own.
    Alone(&'a str),
}

/// `cargo kani list` on one crate: its harnesses in a table on standard output. `--manifest-path` goes before `list`: the subcommand takes none.
pub fn list_command(dir: &str) -> Command {
    let mut c = super::kani_in(dir);
    c.arg("list");
    c
}

/// One harness proved alone: the crate's proof run with a single job, narrowed to the harness. `--exact` matches the whole name, so that a harness
/// whose name is the start of another's does not run the other too.
pub fn alone_command(dir: &str, harness: &str) -> Command {
    let mut c = prove_command(dir, 1);
    c.args(["--harness", harness, "--exact"]);
    c
}

/// The harness names in the pretty output of `cargo kani list`: the third cell of each row of its "Standard Harnesses" table, in the order it
/// lists them. Its header row and its `Total` row are not harnesses.
pub fn read_list(output: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut in_table = false;
    for line in output.lines().map(str::trim) {
        if line.starts_with("Standard Harnesses") {
            in_table = true;
        } else if in_table && line.starts_with('|') {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let [_, first, _, harness, ..] = cells.as_slice() else { continue };
            if first.is_empty() && is_name(harness) && *harness != "Harness" {
                names.push((*harness).to_owned());
            }
        }
    }
    names
}

/// Whether `text` reads as the path of a harness (`kani_proofs::name`): letters, digits, `_` and `::` only.
fn is_name(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b':')
}

/// What a crate's proof came to when it passed: how many harnesses were proved, and which of them needed a run of their own.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Proved {
    pub harnesses: usize,
    /// The harnesses the first run left without a result and a run of their own proved.
    pub alone: Vec<String>,
}

/// The `run` of the proof of a crate: the directory, what to do there, and what `cargo kani` came to.
pub type Runner<'a> = dyn FnMut(&str, Step<'_>) -> RunResult + 'a;

/// The proof of the crate in `dir`: one `cargo kani` for all its harnesses, `jobs` at a time, judged as it prints. When what it printed is not
/// whole (the driver died, or a harness has no result), the harnesses without a result are run again one at a time and the first run's results
/// stand ([`recover`]). A run that is whole starts no second process.
pub fn prove_crate(dir: &str, jobs: usize, run: &mut Runner<'_>) -> Result<Proved, String> {
    let (succeeded, printed) = run(dir, Step::All(jobs)).map_err(|e| format!("{dir}: {e}"))?;
    let report = read_report(&printed);
    if report.is_whole() {
        return judge(dir, succeeded, &printed).map(|harnesses| Proved { harnesses, alone: Vec::new() });
    }
    recover(dir, (succeeded, &printed), report, run)
}

/// The harnesses of the crate in `dir`, from Kani's own list.
fn listed(dir: &str, run: &mut Runner<'_>) -> Result<Vec<String>, String> {
    let (succeeded, text) = run(dir, Step::List)?;
    let names = read_list(&text);
    match (succeeded, names.is_empty()) {
        (true, false) => Ok(names),
        (true, true) => Err("it listed no harness".into()),
        (false, _) => Err("`cargo kani list` failed".into()),
    }
}

/// Adds what `other` found to `report`: the results of a harness run alone join those the first run printed.
fn absorb(report: &mut Report, other: Report) {
    for (into, from) in [
        (&mut report.started, other.started),
        (&mut report.finished, other.finished),
        (&mut report.failed, other.failed),
        (&mut report.timed_out, other.timed_out),
        (&mut report.unreached, other.unreached),
    ] {
        for name in from {
            if !into.contains(&name) {
                into.push(name);
            }
        }
    }
}

/// The words for harnesses with no result when run alone.
fn no_result_words(names: &[String]) -> String {
    format!(
        "{} gave no result even when run alone (the solver ended without an answer, most likely for want of memory: give the run more, or make the \
         harness smaller; docs/development.md, Proofs): {}",
        names.len(),
        names.join(", ")
    )
}

/// What a harness run alone came to: `Ok(Some)` of its report when it has a result, `Ok(None)` when it has none, and the error when the run could not
/// start.
fn alone_result(dir: &str, harness: &str, run: &mut Runner<'_>) -> Result<Option<Report>, String> {
    let (_, printed) = run(dir, Step::Alone(harness))?;
    let report = read_report(&printed);
    Ok(report.finished.iter().any(|h| h == harness).then_some(report))
}

/// The proof of a crate whose first run was not whole: `first` is its exit status and what it printed, and `report` what that said. The harnesses
/// that have no result are the crate's (Kani's list; the ones the run began when the list cannot be had) less the ones with a result.
/// Each is run alone, and its result joins the first run's: the crate passes when every one has a result and none is a problem.
fn recover(dir: &str, first: (bool, &str), report: Report, run: &mut Runner<'_>) -> Result<Proved, String> {
    let list = listed(dir, run);
    let expected = match &list {
        Ok(names) => names.clone(),
        Err(_) => report.started.clone(),
    };
    if expected.is_empty() {
        // Nothing says which harnesses the crate has, and the run began none: it did not get so far, and the old verdict has the words for that.
        return judge(dir, first.0, first.1).map(|harnesses| Proved { harnesses, alone: Vec::new() });
    }
    let missing: Vec<String> = expected.iter().filter(|h| !report.finished.contains(h)).cloned().collect();
    eprintln!("kani: {dir}: the run has no result for {} of {} harnesses: proving each of them alone", missing.len(), expected.len());
    let mut combined = report;
    let (mut alone, mut without, mut unstarted) = (Vec::new(), Vec::new(), Vec::new());
    for harness in &missing {
        match alone_result(dir, harness, run) {
            Ok(Some(result)) => {
                if result.passed().any(|h| h == harness) && problems_of(&result).is_empty() {
                    alone.push(harness.clone());
                }
                absorb(&mut combined, result);
            }
            Ok(None) => without.push(harness.clone()),
            Err(why) => unstarted.push(format!("{harness} could not be run alone: {why}")),
        }
    }
    let mut problems = problems_of(&combined);
    problems.extend(unstarted);
    if !without.is_empty() {
        problems.push(no_result_words(&without));
    }
    if let Err(why) = &list {
        problems.push(format!("Kani's list of the crate's harnesses could not be had ({why}), so a harness that never began would go unnoticed"));
    }
    if problems.is_empty() {
        return Ok(Proved { harnesses: expected.len(), alone });
    }
    Err(format!("{dir}: {}", problems.join("; ")))
}
