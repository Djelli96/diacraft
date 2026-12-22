//! What a save costs in memory (brief, Memory): measured, not claimed, each case in a child process under an
//! address-space limit, as the OPC crate's `memory.rs` runs its children. The parent tests run the child by name under `ulimit -v 3000000` and
//! check how it ended: a process that is out of memory *aborts*, and a child that aborts is a failure of the parent.
//!
//! **What was claimed, and was false.** The first version of this file said that a save over the address space is an error and not an abort. It is
//! not by itself: a save holds the caller's model while it reads the file again to compare the model with, so it holds two models; a file near
//! the reader's caps (the reader's own `memory_every_budget_at_once`, plus one rectangle that moves) read in 2.0 GB (1.98 GB: with 720 MB of parts that were never read, see below) and
//! aborted the save at 2.93 GB. A save now estimates what it will hold from the cost the read left on the index ([`diacraft_odg::ReadCost`]) and is refused as
//! `write_limit` before it reads, when that is more than `Limits::max_write_memory` (2.9 GB by default); a file the estimate admits saves.
//!
//! **What went weak, and was put right (2026-11-19).** The every-budget file of this module (`every_budget_input`) was built as the reader's
//! was, with 720 MB of parts that nothing in the drawing names. A read inflates only the parts the drawing names, so those
//! bytes cost the read nothing and the save's estimate nothing (it takes the inflated bytes from the read; a save copies an entry nothing changed by its compressed
//! bytes, a few kilobytes of zeros): the file held a picture of 250 MB, not a package at its 1 GiB, and read in 1.98 GB where the case said 2.0 to 2.7 GB. The
//! save was refused all the same, which is why nothing failed. The 720 MB are now three pictures of 240 MB that frames show, as the reader's case holds them
//! (`read_hostile::every_budget`), so that all 970 MB of media are read and counted, and the child **asserts what it claims** of the read before it saves: the
//! pictures, the bytes inflated, the items and the tree are at the figures the name says (`every_budget_claims`). A change that makes part of the input cost
//! nothing again fails the child, where it only lowered a peak.
//!
//! The figures each child prints on its `RESULT` line say what its input cost and what the save did with it: `items`, `media`, `inflated` and `tree` are what
//! the read left on the index (the units of the estimate), `gate` is the estimate, `baseline_items` the items of the file read again (0 when the save was refused
//! before it read), and `scanned` and `copied` the bytes the save scanned and copied. A case whose line does not hold what its name claims has gone weak.
//!
//! The measurement of the largest part of the census is an ignored test, run by hand:
//!
//! ```text
//! (ulimit -v 3000000; cargo test -p diacraft-odg --test it write_memory -- --ignored --nocapture --test-threads=1 a_save_of_a_23_mb_part)
//! ```
//!
//! It builds a package whose `content.xml` is about 23 MB (230,000 `draw:rect`s, the size of the largest drawing of the census), reads it, and
//! saves it twice, with a move of the first shape and with a move of the last, and prints on lines starting `RESULT` what each step added to
//! what was resident (`VmHWM` after a reset of the peak through `/proc/self/clear_refs`) and what it had in all. A machine with no `/proc`
//! fails loudly: it measures nothing there, and a green run would say it had.

#![cfg(target_os = "linux")]

use std::process::Command;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Value};
use diacraft_odg::{Limits, OriginalPackage, ReadCost, ShapeIndex, WriteOptions, WriteWork, read_partial, write_counted, write_with};

use crate::drawing::Drawing;
use crate::read_hostile::{SHAPES_AT_ONCE, part_by_part, picture, unshared_rects};
use crate::write_core::{Open, PNG, assert_reads_back, move_by, open_bytes};

const SCENARIO: &str = "ODG_WRITE_MEMORY_SCENARIO";

/// A line of `/proc/self/status`, in kibibytes: a missing one is a failure and not a zero.
fn status_kib(key: &str) -> u64 {
    let text = std::fs::read_to_string("/proc/self/status").unwrap_or_else(|e| panic!("this test needs /proc/self/status (Linux): {e}"));
    text.lines()
        .find_map(|l| l.strip_prefix(key))
        .and_then(|rest| rest.trim_start_matches(':').split_whitespace().next().and_then(|n| n.parse().ok()))
        .unwrap_or_else(|| panic!("no {key} line in /proc/self/status"))
}
    (status_kib("VmRSS"), reset)
}

fn report(what: &str, (base, reset): (u64, bool)) {
    let peak = status_kib("VmHWM");
    let added = if reset { format!("{}KiB", peak.saturating_sub(base)) } else { "unreset".to_owned() };
    println!("\nRESULT {what} Added={added} VmHWM={peak}KiB VmRSS={}KiB VmPeak={}KiB", status_kib("VmRSS"), status_kib("VmPeak"));
/// The pictures of the every-budget file, in bytes: one of 250 MB shown by four frames and three of 240 MB shown by one frame each. Every one of them is a part the
/// drawing names, so the read inflates it and counts it (`ReadCost::media_bytes` and `inflated_bytes`): **parts nothing names are not inflated, and would cost
/// nothing** (the file held 720 MB of them before a change).
const EVERY_BUDGET_MEDIA: u64 = 250_000_000 + 3 * 240_000_000;

/// What the every-budget file must cost the read for the case to hold what its name says: all of its media read and inflated, the items near their cap of 20 million
/// and a tree near its cap of 4 million. Asserted by the child before it saves, from the cost the read left on the index.
fn every_budget_claims(cost: &ReadCost) {
    assert_eq!(cost.media_bytes, EVERY_BUDGET_MEDIA, "every picture of the file is read and counted once: {cost:?}");
    assert!(cost.inflated_bytes >= EVERY_BUDGET_MEDIA, "the read inflated every picture, and the parts besides: {cost:?}");
    assert!(cost.items >= 19_500_000, "the items are near their cap of 20 million: {cost:?}");
    assert!(cost.tree_nodes >= 3_900_000, "a tree is near its cap of 4 million: {cost:?}");
}

/// The reader's every-budget input (`read_hostile::every_budget`: the package at its 1 GiB **and all of it parts the drawing names**, both trees near their caps, the
/// items and the text near theirs, a 250 MB picture shown by four frames and three of 240 MB shown by one frame each) with one rectangle, `mover`, first on the page.
fn every_budget_input() -> Vec<u8> {
    let polygon = r#"<draw:regular-polygon svg:width="1cm" svg:height="1cm" draw:corners="49000" draw:concave="true" draw:sharpness="50%"/>"#;
    let frame = r#"<draw:frame svg:width="1cm" svg:height="1cm"><draw:image xlink:href="Pictures/big.png"/></draw:frame>"#;
    let spaces =
        format!(r#"<draw:rect svg:width="1cm" svg:height="1cm"><text:p>{}</text:p></draw:rect>"#, r#"<text:s text:c="65536"/>"#.repeat(1_023));
    let mut d = Drawing::a4();
    d.ns.push_str(r#" xmlns:x="urn:example:filler""#);
    d.fonts = format!(r#"<style:font-face style:name="F" svg:font-family="{}"/>"#, "f".repeat(1_000_000));
    let named: String = (0..4_000)
        .map(|k| format!(r#"<style:style style:name="P{k}" style:family="paragraph"><style:text-properties style:font-name="F"/></style:style>"#))
        .collect();
    // **The filler is held ** (a child of `office:master-styles` and of `office:drawing` that nothing reads is kept for the `.diacraft` copy), at 13 items for each
    // child that stands alone and 3 for each inside one that holds them all (`unread.rs`): the filler is **one element that holds the nodes**, so that the tree is near its cap with
    // the items still the path points' (the case was 154,999 corners in each of two polygons with the filler uncharged; it is 49,000, since the filler now takes 11.3 million items).
    d.common = named;
    d.masters.push_str(&format!("<x:w>{}</x:w>", "<x:i/>".repeat(diacraft_odg::limits::MAX_READ_XML_NODES / 2 - 20_000)));
    let mover = r#"<draw:rect draw:name="mover" svg:x="1cm" svg:y="1cm" svg:width="1cm" svg:height="1cm"/>"#;
    // The big picture shown by four frames, and each of the three others by one.
    let frames = frame.repeat(4) + &["b", "c", "d"].iter().map(|n| frame.replace("big", n)).collect::<String>();
    d.pages = format!(
        r#"<draw:page draw:name="p" draw:master-page-name="Default">{mover}{frames}{polygon}{polygon}{spaces}{}</draw:page><x:w>{}</x:w>"#,
        unshared_rects(SHAPES_AT_ONCE),
        "<x:i/>".repeat(diacraft_odg::limits::MAX_READ_XML_NODES / 2 - 60_000)
    );
    let extra = ["Pictures/big.png", "Pictures/b.png", "Pictures/c.png", "Pictures/d.png"];
    part_by_part(d, &extra, &|name| picture(if name.ends_with("big.png") { 250_000_000 } else { 240_000_000 }))
}

/// The review's input: `heavy` rectangles each with a foreign attribute of 1 MB of random letters (which neither compresses nor
/// shares), then `rows` custom shapes of every row kind, and one rectangle, `mover`, first on the page. With 250 and 175 the file is about 189 MB
/// packed, its `content.xml` 254 MB, and its reader's items 16.6 million: the reader reads it under `ulimit -v 3000000`, and the save once
/// aborted the process in the buffer it deflated the part into.
        status_kib("VmHWM"),
        status_kib("VmPeak")
    println!("\nSTART VmSize={}KiB", status_kib("VmSize"));
        // The reader's every-budget input: it reads, and the save that follows is refused with a class, where it once aborted the process.
        "every_budget_refused" => {
            let (how, cost) = save_and_report(&scenario, every_budget_input(), |index| index);
            every_budget_claims(&cost);
            assert_eq!(how.as_ref().err().copied(), Some("write_limit"));
        }
        // The same file with the index nothing read (the only one code outside the crate can make): refused before a byte of it is read.
        "every_budget_default_index" => {
            let (how, cost) = save_and_report(&scenario, every_budget_input(), |_| ShapeIndex::default());
            every_budget_claims(&cost);
        // A drawing of 300,000 rectangles, 16.5 million items, near the most the save's gate admits of them (308,000 at 64 bytes an item; 330,000 saved at
        // 54, and the most was about 349,000): it saves.
        "rects_300k_saves" => {
            let saved = write_counted(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &options, &mut work)
                status_kib("VmHWM"),
                status_kib("VmPeak")
        // Security finding (MEDIUM): a paragraph of a thousand `text:s` of `text:c="999999"` each, which the reader clamps to 65,536 and reads as 65 MB of
        // spaces (under its cap of 64 MiB). A retext of it was a million characters built for each element and a copy of the paragraph as characters
        // four bytes each; it is now refused in words before anything is built, and the process stays small. A paragraph of five such elements, which
        // the retext holds, is written and reads back.
        "retext_many_spaces" => {
                let s = crate::write_core::shape_mut(&mut o.doc, 0, 1);
                        diacraft_doc::TextPart::Chars(c) if c.ends_with('b') => {
                            diacraft_doc::TextPart::Chars(Arc::from(format!("{}c", &c[..c.len() - 1])))
                        }
            println!("\nRESULT retext_many_spaces class={class} VmHWM={}KiB", status_kib("VmHWM"));
            let saved = write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default())
                .expect("a paragraph of five saves");
        // A paragraph of 60 MiB of raw white space (clean, peak 316 MB, and refused as a mismatch). It is written: the white
        // space of raw text is one character to the reader and to the writer, counted as such before anything is built.
        "retext_huge_white_space" => {
            let s = crate::write_core::shape_mut(&mut o.doc, 0, 1);
            println!("\nRESULT retext_huge_white_space class={class} VmHWM={}KiB", status_kib("VmHWM"));
        // The review's input: 150,000 rectangles read, then 1.9 GB of text put into their cells after the read. The model grew past what
        // the read's cost says, which the gate once did not count; it is refused before the file is read again and before a shape is compared.
        "grown_by_text_refused" => {
            let saved = write_counted(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &options, &mut work);
                status_kib("VmHWM"),
                status_kib("VmPeak")
        // 330,000 rectangles read, then 1,200 `User` rows named 1 MiB each put on one shape (1.26 GB of row names, which the
        // figures did not see: the gate passed it and the save aborted the process at the second read, status 134). Refused as `write_limit` before
        // the file is read again and before a shape is compared.
        "rows_grown_refused" => {
            let saved = write_counted(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &options, &mut work);
                status_kib("VmHWM"),
                status_kib("VmPeak")
        // The review's input: 250 shapes with a foreign attribute of 1 MB of random letters each, and 175 custom shapes of every row
        // kind. A clean refusal, a class and no abort; and with 100 such shapes a save or a clean refusal.
        "kept_random_250" => {
            let (how, _) = save_and_report(&scenario, kept_random_input(250, 175), |index| index);
        "kept_random_250_open" => {
            let (how, _) = save_and_report(&scenario, kept_random_input(250, 175), |index| index);
        "kept_random_100" => {
            let (how, _) = save_and_report(&scenario, kept_random_input(100, 175), |index| index);
        other => panic!("no scenario {other}"),
    }
}

/// Runs the child's `scenario` under `ulimit -v limit_kib`: whether it ended well, and what it printed.
fn run_child(scenario: &str, limit_kib: u64) -> (bool, String) {
    let exe = std::env::current_exe().expect("the path of this test binary");
    let script = format!("ulimit -v {limit_kib} && exec \"$0\" --exact write_memory::child --ignored --nocapture --test-threads=1");
    let out = Command::new("/bin/sh").arg("-c").arg(script).arg(exe).env(SCENARIO, scenario).output().expect("run /bin/sh");
    let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned());
    if !out.status.success() {
        eprintln!("child `{scenario}` under {limit_kib} KiB ended with {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}", out.status);
    }
    (out.status.success(), stdout)
}
    let (ended_well, stdout) = run_child("every_budget_refused", 3_000_000);
    // Refused before the second read, not after it: the peak is the first read's (2.66 GB measured on beast, 2026-11-19, release: the pictures are read), not two
    // models' (a second read does not fit the child's address space at all; the estimate for this file is 6.1 GB).
    let (ended_well, stdout) = run_child("grown_by_text_refused", 3_000_000);
    let (ended_well, stdout) = run_child("rows_grown_refused", 3_000_000);
    let (ended_well, stdout) = run_child("retext_many_spaces", 3_000_000);
    let (ended_well, stdout) = run_child("retext_huge_white_space", 3_000_000);
    let (ended_well, stdout) = run_child("rects_300k_saves", 3_000_000);
    // The re-review's input: a 189 MB file whose cost is in text the reader's figures do not see. The save aborted at 2.75 GB.
    let (ended_well, stdout) = run_child("kept_random_250", 3_000_000);
    // beast, 2026-11-19, release; a model that grew by that much would end this run as an error with a class, which the case accepts), where on the code before
    // the buffer the part is deflated into doubled to 256 MiB and aborted the process. Each ends as a save or as an error with a class.
    for limit in [2_600_000, 3_000_000] {
        let (ended_well, stdout) = run_child("kept_random_250_open", limit);
    let (ended_well, stdout) = run_child("kept_random_100", 3_000_000);
    // read it used to start aborted the process.
    let (ended_well, stdout) = run_child("every_budget_default_index", 3_000_000);
    // The peak is the first read's (2.66 GB measured, as above): nothing was read again.
