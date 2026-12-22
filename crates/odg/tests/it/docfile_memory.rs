use std::process::Command;
/// A line of `/proc/self/status`, in kibibytes.
fn status_kib(key: &str) -> u64 {
    let text = std::fs::read_to_string("/proc/self/status").unwrap_or_else(|e| panic!("this test needs /proc/self/status (Linux): {e}"));
    text.lines()
        .find_map(|l| l.strip_prefix(key))
        .and_then(|rest| rest.trim_start_matches(':').split_whitespace().next().and_then(|n| n.parse().ok()))
        .unwrap_or_else(|| panic!("no {key} line in /proc/self/status"))
}

    let o = crate::docfile::base();
    println!("\nSTART VmSize={}KiB", status_kib("VmSize"));
    match scenario.as_str() {
        "a_master_of_300000_shapes" => {
                status_kib("VmHWM")
                crate::write_core::assert_reads_back(&scenario, &made);
            }
        }
        "a_master_of_1200000_cells" => {
            let (class, work, _) = save_master(20_000, 60);
            println!("\nRESULT {scenario} class={class} held={} trees={} VmHWM={}KiB", work.docfile_held, work.docfile_trees, status_kib("VmHWM"));
        "a_file_of_3900000_shapes" => {
            let shapes = r#"<diacraft:shape/>"#.repeat(3_900_000);
            let file = crate::docfile_cost::file_of(&format!(r#"<diacraft:master id="1">{shapes}</diacraft:master>"#));
            drop(shapes);
            let package = crate::docfile_cost::package_with(&file);
            println!("\nRESULT {scenario} class={class} items={} VmHWM={}KiB", report.work.items, status_kib("VmHWM"));
            // The master holds more shapes than a part may (a million): the codec refuses it before it has built them, and the master is damaged and left out with a word
            // (reading never fails the drawing for what the document file holds, the design's 7.3), or the reader's items are spent first.
        "masters_of_60_shapes_to_the_budget" => {
            let master = format!(r#"<diacraft:master id="1">{}</diacraft:master>"#, r#"<diacraft:shape/>"#.repeat(60));
            let file = crate::docfile_cost::file_of(&master.repeat(60_000));
            drop(master);
            let package = crate::docfile_cost::package_with(&file);
            println!("\nRESULT {scenario} class={class} items={} VmHWM={}KiB", report.work.items, status_kib("VmHWM"));
        "twelve_masters_of_100mb_of_kept_text" => {
            // The slots of a master's shapes were no figure of the gate, so masters that held 100 MB of kept text each passed it (125 KB held for a tree of
            let o = crate::docfile::base();
            println!("\nRESULT {scenario} class={class} held={} trees={} VmHWM={}KiB", work.docfile_held, work.docfile_trees, status_kib("VmHWM"));
        "a_file_of_3900000_masters" => {
            // A pass that gave every master a declaration before any was charged took 8.4 seconds and 1.6 GB for these, where the file takes 0.5 GB.
            let file = crate::docfile_cost::file_of(&r#"<diacraft:master/>"#.repeat(3_900_000));
            let package = crate::docfile_cost::package_with(&file);
            let peak = status_kib("VmHWM");
        "a_large_master_declared" | "a_large_master_undeclared" => {
            // And the scan of this task's commits: a master without a declaration of the namespace of its own (the root declares it for its children) was
            let declared =
                if scenario.ends_with("undeclared") { String::new() } else { format!(r#" xmlns:diacraft="{}""#, diacraft_doc::DIACRAFT_URN) };
            let file = crate::docfile_cost::file_of(&format!(r#"<diacraft:master id="1"{declared}>{shapes}</diacraft:master>"#));
            drop(shapes);
            let package = crate::docfile_cost::package_with(&file);
                status_kib("VmHWM")
        "four_million_masters_of_id_0" => {
            // The report, concern 5: a model of four million masters of id 0 is no file the reader reads (it reads 65,536), and the save says so, in words, before any
            // tree of the file is made: no master's tree, no memory beside the model but the model's own.
            let o = crate::docfile::base();
            println!("\nRESULT {scenario} class={class} trees={} VmHWM={}KiB {words}", work.docfile_trees, status_kib("VmHWM"));
        other => panic!("no scenario {other}"),
    }
}

/// Runs the child's `scenario` under `ulimit -v limit_kib`: whether it ended well, and what it printed.
fn run_child(scenario: &str, limit_kib: u64) -> (bool, String) {
    let exe = std::env::current_exe().expect("the path of this test binary");
    let script = format!("ulimit -v {limit_kib} && exec \"$0\" --exact docfile_memory::child --ignored --nocapture --test-threads=1");
    let out = Command::new("/bin/sh").arg("-c").arg(script).arg(exe).env(SCENARIO, scenario).output().expect("run /bin/sh");
    let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned());
    if !out.status.success() {
        eprintln!("child `{scenario}` under {limit_kib} KiB ended with {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}", out.status);
    }
    (out.status.success(), stdout)
}
    let (ended_well, stdout) = run_child("a_master_of_300000_shapes", 3_000_000);
    let (ended_well, stdout) = run_child("a_master_of_1200000_cells", 3_000_000);
    let (ended_well, stdout) = run_child("a_file_of_3900000_shapes", 3_000_000);
    let (ended_well, stdout) = run_child("four_million_masters_of_id_0", 3_000_000);
    let (ended_well, stdout) = run_child("masters_of_60_shapes_to_the_budget", 3_000_000);
    let (ended_well, stdout) = run_child("twelve_masters_of_100mb_of_kept_text", 3_000_000);
    let (ended_well, stdout) = run_child("a_file_of_3900000_masters", 3_000_000);
    let (a_well, declared) = run_child("a_large_master_declared", 3_000_000);
    let (b_well, undeclared) = run_child("a_large_master_undeclared", 3_000_000);
