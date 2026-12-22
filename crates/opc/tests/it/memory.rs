//! What hostile packages cost, measured under an address-space limit.
//!
//! A limit that is only a number in the code says nothing about memory, and an allocation that fails *aborts* the program (Rust's
//! default). So the claims "a refused package costs nothing" and "memory that runs out is an error and not an abort" are
//! measured: each scenario runs in a child process under `ulimit -v` (a cap on the address space), and the parent checks what the
//! child printed and how it ended. Linux only: `ulimit -v` is the tool, and the other systems have no equivalent that a shell
//! gives, so on them this file is not compiled (the numbers in the crate documentation were measured here). What the limits *do* is
//! tested on every platform, with small limits, in `limits.rs`; what is left to Linux is the real allocation of a gigabyte and the
//! measured bounds.
//!
//! The child is an ignored test (`child`) that the parent runs by name; run alone it fails, and it prints its measurements
//! (`VmPeak`, `VmHWM` from `/proc/self/status`) on a line starting `RESULT`. A machine with no `/proc` fails these tests, loudly:
//! they measure nothing there, and a green run would say they had. A machine that refuses the reset of the peak (see `begin_read`)
//! cannot say what a read added, and says so on the standard error where the bound on it would have been checked.

#![cfg(target_os = "linux")]

use std::process::Command;
    let text = std::fs::read_to_string("/proc/self/status").unwrap_or_else(|e| panic!("these tests need /proc/self/status (Linux): {e}"));
    text.lines()
        .find_map(|l| l.strip_prefix(key))
        .and_then(|rest| rest.trim_start_matches(':').split_whitespace().next().and_then(|n| n.parse().ok()))
        .unwrap_or_else(|| panic!("no {key} line in /proc/self/status:\n{text}"))
}

        // Headers that claim sizes from 2 GiB to 16 EiB for a few hundred bytes: refused with nothing allocated for them.
        "refuse_big_claims" => {
        // Real data, over what the address space holds: part after part of 32 MiB, ten of them, each honest and within the
        // limits, under a cap that holds six. Memory runs out and the answer is an error.
        "inflate_past_the_address_space" => {
        // The same, with a header that lies low (it says 10 bytes): the buffer is not reserved from the claim, so it grows as the
        // bytes come, and growth that fails is an error as well. 200 MiB of zeros under an address space that holds about 160 MiB.
        "inflate_past_the_address_space_with_a_lying_header" => {
        // One part at the per-part limit's order of size, to see what an honest large part costs. 64 MiB here.
        "one_large_part" => {
        // A million entries, 90 MB: refused as too many parts. What did the directory cost before that was known?
        "million_entries" => {
        // Fifty thousand real entries, the part limit exactly: the most the spec lets a directory hold.
        "fifty_thousand_entries" => {
        // The largest tree the default limits allow: just under six million items.
        "largest_xml_tree" => {
        "tree_over_the_limit" => {
        // 1,000 rows, each with 64 KB of empty extra records (16,000 of them): a file of 64 MB (the largest real one) that the reader walks
        // for what its extra fields hold. Nothing of them is kept, so what it costs is the file and the time to look.
        "extra_records_64mb" => {
        // Rows behind a stub, and past the row limit: 1.5 million rows of 50 bytes (75 MB), refused from the count before a row is read.
        "rows_behind_a_stub" => {
        // As many rows as OPC_ROWS says (25,000 by default; the row limit is 100,016), each with the longest name a part may have, half of
        // them folders, the rest parts: what the directory read costs at its worst.
        "longest_names" => {
        // The names as written are kept as well when a Unicode path field gives a row another name, so the worst is 50,000 parts
        // that each have both, of 1,016 bytes each (the limit is 1,024), and a field of the same size in each row's extra field. OPC_FIELDS=0
        // makes the same rows with no field (the name is then kept once), for the difference.
        "names_with_fields" => {
        // Behaviourally: four parts of 256 MiB (the part limit) are 1 GiB, the package limit, and read; a fifth is refused by
        // default, from the headers, before anything is inflated; and a larger `Limits` opens all five. (The parts are zeros at a ratio of
        // about 518, under the cap of 1,000; the archive of five is 3 MB.)
        "package_cap" => {
            let read_four =
                Package::read(&four, &Limits::default()).map(|p| p.parts().filter(|n| p.part(n).map(<[u8]>::len) == Some(256 << 20)).count());
        // The most that names can cost the check that no name is the prefix of another. 50,000 parts (the part limit), each
        // with the longest name a part may have (1,024 bytes) made of 508 folders `a/` and eight digits, so that every comparison of two
        // names runs past a kilobyte of common bytes. Read twice in one process: this, and 50,000 names of the same size with no folder at
        // all, so that the cost of the depth is told from the cost of the names by the same machine at the same moment.
        "deepest_names" => {
        // A content types stream of about the most the byte limit allows (4 MiB): 60,000 rows of 58 bytes, in a package.
        "largest_content_types" => {
        // The writer's check that no part is the folder of another part, at names as deep as a name may be (1,024 bytes): 2,000 parts whose 506
        // folders are each part's own, since its number is the first of them. What the check holds is a few bytes for each byte of the names, as
        // the reader's sort of the same names holds (`deepest_names`).
        "write_deepest_names" => {
        other => panic!("no scenario {other:?}"),
    }
}

/// Run `scenario` in a child under an address-space limit of `limit_kib`; give what it printed and whether it ended normally.
fn run_child(scenario: &str, limit_kib: u64) -> (bool, String) {
    let exe = std::env::current_exe().expect("the path of this test binary");
    let script = format!("ulimit -v {limit_kib} && exec \"$0\" --exact memory::child --ignored --nocapture --test-threads=1");
    let out = Command::new("/bin/sh").arg("-c").arg(script).arg(exe).env(SCENARIO, scenario).output().expect("run /bin/sh");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    if !out.status.success() {
        eprintln!("child `{scenario}` under {limit_kib} KiB ended with {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}", out.status);
    }
    (out.status.success(), stdout)
}
    let (ok, stdout) = run_child("refuse_big_claims", 400_000);
    let (ok, stdout) = run_child("inflate_past_the_address_space", 300_000);
    let (ok, stdout) = run_child("inflate_past_the_address_space_with_a_lying_header", 300_000);
    let (ok, stdout) = run_child("package_cap", 1_600_000);
    let (ok, stdout) = run_child("inflate_past_the_address_space", 1_500_000);
    let (ok, stdout) = run_child("one_large_part", 700_000);
    let (ok, stdout) = run_child("million_entries", 1_000_000);
    let (ok, stdout) = run_child("fifty_thousand_entries", 400_000);
    let (ok, stdout) = run_child("largest_xml_tree", 2_000_000);
    let (ok, stdout) = run_child("tree_over_the_limit", 2_000_000);
    // Review finding 3: 1,000 rows with 64 KB of empty extra records, a file of 64 MB, took 690 MB with the library this crate used, and
    // died under 400 MB. The extra fields are walked and never kept: bounded here under an address space of 300 MB.
    let (ok, stdout) = run_child("extra_records_64mb", 300_000);
    // Finding 3: 4 million rows behind a stub, 202 MB, took 942 MB and died under 500 MB. Here 1.5 million rows (75 MB) twice (with the first reader: an abort for memory under 400 MB), refused
    // before the first row, under an address space of 400 MB.
    let (ok, stdout) = run_child("rows_behind_a_stub", 400_000);
    // 25,000 rows of 1,024-byte names (about 52 MB): the numbers for the full 100,016 rows are in the crate docs.
    let (ok, stdout) = run_child("longest_names", 600_000);
    let (ok, stdout) = run_child("largest_content_types", 600_000);
    // Review round 2, I3: 50,000 names of 508 folders each (1,024 bytes, a file of 55 MB) took 2.06 s in release and 4.68 s here when the
    let (ok, stdout) = run_child("deepest_names", 600_000);
    let (ok, stdout) = run_child("names_with_fields", 900_000);
    let (ok, stdout) = run_child("write_deepest_names", 2_000_000);
