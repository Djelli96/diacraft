
/// Forgets the peak so far and gives what is resident. A system that refuses the reset leaves the peak holding the earlier steps, and the
/// line says `unreset`.
fn begin() -> (u64, bool) {
    let reset = std::fs::write("/proc/self/clear_refs", "5").is_ok();
}

/// A package of one page of `n` rectangles, the `k`-th at `k` to a few centimetres.
fn rects(n: usize) -> Vec<u8> {
    let body: String = (1..=n)
        .map(|k| {
            format!(
                "\n    <draw:rect draw:name=\"s{k}\" svg:x=\"{}.{}cm\" svg:y=\"3cm\" svg:width=\"4cm\" svg:height=\"2.5cm\"/>",
                k % 997,
                k % 89 + 1
            )
        })
        .collect();
    Drawing::a4().page(&body).bytes()
}

fn kept_random_input(heavy: usize, rows: usize) -> Vec<u8> {
    let mut d = Drawing::a4();
    d.ns.push_str(r#" xmlns:x="urn:example:x""#);
    let mut seed = 12_345u64;
    let alphabet = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut random = |len: usize| -> String {
        (0..len)
            .map(|_| {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                alphabet[((seed >> 33) % 62) as usize] as char
            })
            .collect()
    };
    let kept: String = (0..heavy)
        .map(|k| format!(r#"<draw:rect x:data="{}" svg:x="{}mm" svg:width="1cm" svg:height="1cm"/>"#, random(1_000_000), k % 100))
        .collect();
    let points: String = (0..2_000).map(|i| format!("{} {}", i * 10, i * 5)).collect::<Vec<_>>().join(" ");
    let path = "M 0 0 L 100 100 C 1 2 3 4 5 6 Q 1 2 3 4 U 10800 10800 100 100 0 360 W 0 0 100 100 10 10 50 50 ".repeat(40);
    let custom: String = (0..rows)
        .map(|k| {
            format!(
                r#"<draw:custom-shape svg:x="{}mm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:modifiers="1 2" draw:glue-points="{points}" draw:text-areas="0 0 21600 10800" draw:enhanced-path="{path}"><draw:handle draw:handle-position-x="$0" draw:handle-position-y="top"/></draw:enhanced-geometry><text:p>t</text:p></draw:custom-shape>"#,
                k % 200
            )
        })
        .collect();
    let mover = r#"<draw:rect draw:name="mover" svg:x="1cm" svg:y="1cm" svg:width="1cm" svg:height="1cm"/>"#;
    d.page(&format!("{mover}{kept}{custom}")).bytes()
}

/// What a read of the input cost and what the save did with it, as fields of a `RESULT` line: the items, the media, the bytes inflated and the tree the read left on
/// the index (the units the estimate is made of), and the bytes the save scanned and copied. A case's name and doc claim these; the line is how a rerun sees whether
/// they still hold (a save refused before it read has scanned and copied nothing).
fn cost_fields(cost: &ReadCost, work: &WriteWork) -> String {
    format!(
        "items={} media={} inflated={} tree={} scanned={} copied={}",
        cost.items, cost.media_bytes, cost.inflated_bytes, cost.tree_nodes, work.scan_bytes, work.bytes_copied
    )
}

/// Reads `bytes` as the caller of a save does, moves the first shape and saves, printing on a `RESULT` line how it ended, what the save
/// estimated it would hold, what the input cost the read (`cost_fields`) and the process's peak. `index` is the one a read made unless the scenario passes
/// another. Gives how the save ended and what the read cost.
fn save_and_report(scenario: &str, bytes: Vec<u8>, index_of: impl FnOnce(ShapeIndex) -> ShapeIndex) -> (Result<usize, &'static str>, ReadCost) {
    let (read, report_of_read) = read_partial(&bytes, &Limits::default());
    let Ok(doc) = read else { panic!("the file did not read: {:?}", read.err().map(|e| e.class())) };
    let read_cost = *report_of_read.index.read_cost();
    let mut o = Open { bytes, doc, index: index_of(report_of_read.index.clone()) };
    drop(report_of_read);
    move_by(&mut o.doc, 0, 1, 1.0, 0.0);
    let reader_figure = o.index.read_cost().save_bytes();
    // A scenario named `..._open` runs with the gate open, which is how the allocations behind it are tried: they must fail as an error.
    let limits = if scenario.ends_with("_open") { Limits { max_write_memory: u64::MAX, ..Limits::default() } } else { Limits::default() };
    let options = WriteOptions { thumbnail: Some(PNG.to_vec()), limits, ..WriteOptions::default() };
    let mut work = WriteWork::default();
    let saved = write_counted(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &options, &mut work);
    let how = match &saved {
        Ok(w) => Ok(w.bytes.len()),
        Err(e) => Err(e.class()),
    };
    println!(
        "\nRESULT {scenario} class={} gate={} reader_figure={reader_figure} file={} {} baseline_items={} VmHWM={}KiB VmPeak={}KiB",
        how.as_ref().err().copied().unwrap_or("saved"),
        work.estimated_memory,
        o.bytes.len(),
        cost_fields(&read_cost, &work),
        work.baseline_read.items,
    );
    // A save that was made gives a file the reader reads: checked with everything the save held let go, so that the check costs one read.
    let made = saved.ok().map(|w| w.bytes);
    drop(o);
    if let Some(bytes) = made {
        assert_reads_back(scenario, &bytes);
    }
    (how, read_cost)
}

/// The child's scenarios, one per call.
#[test]
#[ignore = "run by the tests below under `ulimit -v`; alone it needs the scenario in the environment"]
fn child() {
    let scenario = std::env::var(SCENARIO).expect("run by a parent test, with the scenario in the environment");
    let options = WriteOptions { thumbnail: Some(PNG.to_vec()), ..WriteOptions::default() };
    match scenario.as_str() {
    assert_eq!(how.as_ref().err().copied(), Some("write_mismatch"));
}
    let mut o = open_bytes(rects(300_000));
    move_by(&mut o.doc, 0, 300_000, 1.0, 0.0);
    let mut work = WriteWork::default();
        .unwrap_or_else(|e| panic!("the save of 300,000 rectangles was refused: {} ({e})", e.class()));
    assert!(saved.edited);
    println!(
        "\nRESULT rects_300k_saves class=saved gate={} reader_figure={} file={} {} baseline_items={} VmHWM={}KiB VmPeak={}KiB",
        work.estimated_memory,
        o.index.read_cost().save_bytes(),
        o.bytes.len(),
        cost_fields(o.index.read_cost(), &work),
        work.baseline_read.items,
    );
    let made = saved.bytes;
    drop(o);
    assert_reads_back("rects_300k_saves", &made);
}
    let spaces = |n: usize| format!("<text:p>a{}b</text:p>", r#"<text:s text:c="999999"/>"#.repeat(n));
    let geometry = r#"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/>"#;
    let shape = |n: usize| {
        format!(
            r#"<draw:custom-shape draw:name="s" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm">{}{geometry}</draw:custom-shape>"#,
            spaces(n)
        )
    };
    let retype = |o: &mut Open| {
        let parts = s.text.as_ref().expect("text").parts.clone();
        let parts = parts
            .into_iter()
            .map(|p| match p {
                other => other,
            })
            .collect();
        s.text = Some(Arc::new(diacraft_doc::Text { parts, ..Default::default() }));
    };
    let mut o = open_bytes(Drawing::a4().page(&shape(1_000)).bytes());
    assert!(o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().text.is_some(), "the reader read the paragraph");
    retype(&mut o);
    let refused = write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default());
    let class = refused.as_ref().err().map_or("saved", |e| e.class());
    assert_eq!(class, "write_unsupported", "{:?}", refused.map(|w| w.bytes.len()));
    drop(o);
    let mut o = open_bytes(Drawing::a4().page(&shape(5)).bytes());
    retype(&mut o);
    let back = open_bytes(saved.bytes);
    let text = |d: &diacraft_doc::Document| match d.pages.get(0).unwrap().shapes.get(0).unwrap().text.as_ref().unwrap().parts.first() {
        Some(diacraft_doc::TextPart::Chars(c)) => c.to_string(),
        _ => String::new(),
    };
    assert!(text(&back.doc).ends_with('c') && text(&back.doc).chars().count() == 2 + 5 * 65_536, "{}", text(&back.doc).chars().count());
}
    let geometry = r#"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/>"#;
    let spaces = " ".repeat(60 << 20);
    let body = format!(
        r#"<draw:custom-shape draw:name="s" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><text:p>a{spaces}b</text:p>{geometry}</draw:custom-shape>"#
    );
    drop(spaces);
    let mut o = open_bytes(Drawing::a4().page(&body).bytes());
    drop(body);
    s.text = Some(Arc::new(diacraft_doc::Text { parts: vec![diacraft_doc::TextPart::Chars(Arc::from("a c"))], ..Default::default() }));
    let saved = write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default());
    let class = saved.as_ref().err().map_or("saved", |e| e.class());
    if let Ok(made) = &saved {
        assert_reads_back("retext_huge_white_space", &made.bytes);
    }
    assert_eq!(class, "saved", "{:?}", saved.map(|w| w.bytes.len()));
}
    let mut o = open_bytes(rects(150_000));
    let big = "x".repeat(12_700);
    {
        let page = Arc::make_mut(o.doc.pages.get_mut(0).expect("a page"));
        for at in 0..150_000usize {
            let shape = Arc::make_mut(page.shapes.get_mut(at).expect("a shape"));
            Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Comment"), Cell::constant(Value::from_text(&big)));
        }
    }
    move_by(&mut o.doc, 0, 1, 1.0, 0.0);
    let mut work = WriteWork::default();
    let class = saved.as_ref().err().map_or("saved", |e| e.class());
    println!(
        "\nRESULT grown_by_text_refused class={class} gate={} grown={} compared={} baseline_items={} {} VmHWM={}KiB VmPeak={}KiB",
        work.estimated_memory,
        work.grown_bytes,
        work.shapes_compared,
        work.baseline_read.items,
        cost_fields(o.index.read_cost(), &work),
    );
    assert_eq!(class, "write_limit");
    assert_eq!(work.shapes_compared, 0, "refused before a shape was compared");
    assert_eq!(work.baseline_read.items, 0, "refused before the file was read again");
    assert!(work.grown_bytes >= 1_900_000_000, "the growth is the text put in: {}", work.grown_bytes);
}
    let mut o = open_bytes(rects(330_000));
    let name = "y".repeat(1 << 20);
    {
        let page = Arc::make_mut(o.doc.pages.get_mut(0).expect("a page"));
        let shape = Arc::make_mut(page.shapes.get_mut(5).expect("a shape"));
        let mut user = diacraft_doc::Section::new("User", None);
        for k in 0..1_200 {
            user.rows.push(Arc::new(diacraft_doc::Row { name: Some(Arc::from(format!("{name}{k}"))), ..diacraft_doc::Row::default() }));
        }
        Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(user));
    }
    drop(name);
    move_by(&mut o.doc, 0, 1, 1.0, 0.0);
    let mut work = WriteWork::default();
    let class = saved.as_ref().err().map_or("saved", |e| e.class());
    println!(
        "\nRESULT rows_grown_refused class={class} gate={} grown={} compared={} baseline_items={} {} VmHWM={}KiB VmPeak={}KiB",
        work.estimated_memory,
        work.grown_bytes,
        work.shapes_compared,
        work.baseline_read.items,
        cost_fields(o.index.read_cost(), &work),
    );
    assert_eq!(class, "write_limit");
    assert_eq!(work.shapes_compared, 0, "refused before a shape was compared");
    assert_eq!(work.baseline_read.items, 0, "refused before the file was read again");
    assert!(work.grown_bytes >= 1_200 * (1 << 20), "the growth is the names put in: {}", work.grown_bytes);
}
    assert!(matches!(how.as_ref().err().copied(), Some("write_limit" | "out_of_memory")), "{how:?}");
}
    assert!(how.is_ok() || matches!(how.as_ref().err().copied(), Some("write_limit" | "out_of_memory")), "{how:?}");
}
    assert!(how.is_ok() || matches!(how.as_ref().err().copied(), Some("write_limit" | "out_of_memory")), "{how:?}");
}

/// The peak (`VmHWM`) a child printed on its `RESULT` line, in KiB.
fn peak_of(stdout: &str) -> u64 {
    stdout.split("VmHWM=").nth(1).and_then(|rest| rest.split("KiB").next()).and_then(|n| n.parse().ok()).unwrap_or(u64::MAX)
}

/// A child's  line, in words: what it ended as, the gate's estimate and the peak it reached (the report's table is made of these).
fn result_line(stdout: &str) -> String {
    stdout.lines().find(|l| l.starts_with("RESULT")).unwrap_or("no RESULT line").to_owned()
}

/// The number after  on a child's  line.
fn field_of(stdout: &str, key: &str) -> u64 {
    let line = result_line(stdout);
    line.split(key)
        .nth(1)
        .and_then(|rest| rest.trim_start_matches('=').split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(u64::MAX)
}

#[test]
fn a_save_of_the_every_budget_file_is_refused_with_a_class_under_the_limit_and_does_not_abort() {
    assert!(ended_well, "the child aborted, or its assertion failed: {stdout}");
    assert!(stdout.contains("RESULT every_budget_refused class=write_limit"), "{stdout}");
    assert!(peak_of(&stdout) < 2_800_000, "peak {} KiB: the file was read again", peak_of(&stdout));
    eprintln!("{}", result_line(&stdout));
}

#[test]
fn a_model_grown_by_2_gb_of_cell_text_after_the_read_is_refused_before_the_file_is_read_again_and_does_not_abort() {
    // The gate counted what the read cost and not what the caller had done to the model since.
    assert!(ended_well, "the child aborted, or its assertion failed: {stdout}");
    assert!(stdout.contains("RESULT grown_by_text_refused class=write_limit"), "{stdout}");
    assert!(field_of(&stdout, "grown") >= 1_900_000_000, "{}", result_line(&stdout));
    assert_eq!(field_of(&stdout, "compared"), 0, "{}", result_line(&stdout));
    // The model and its text, and not a second model: the peak is the growth and the first read.
    assert!(peak_of(&stdout) < 2_800_000, "peak {} KiB", peak_of(&stdout));
    eprintln!("{}", result_line(&stdout));
}

#[test]
fn a_model_grown_by_1_2_gb_of_row_names_after_the_read_is_refused_before_the_file_is_read_again_and_does_not_abort() {
    // The figures counted cells and text and not rows, sections, kept attributes or names.
    assert!(ended_well, "the child aborted, or its assertion failed: {stdout}");
    assert!(stdout.contains("RESULT rows_grown_refused class=write_limit"), "{stdout}");
    assert!(field_of(&stdout, "grown") >= 1_200 * (1 << 20), "{}", result_line(&stdout));
    assert_eq!(field_of(&stdout, "compared"), 0, "{}", result_line(&stdout));
    eprintln!("{}", result_line(&stdout));
}

#[test]
fn a_retext_of_a_paragraph_of_a_thousand_counted_spaces_is_refused_before_anything_is_built_and_does_not_abort() {
    assert!(ended_well, "the child aborted, or its assertion failed: {stdout}");
    assert!(stdout.contains("RESULT retext_many_spaces class=write_unsupported"), "{stdout}");
    // The model of a 65 MB paragraph, the file read again and the part: well under a second paragraph built as characters.
    assert!(peak_of(&stdout) < 1_500_000, "peak {} KiB", peak_of(&stdout));
    eprintln!("{}", result_line(&stdout));
}

#[test]
fn a_retext_of_a_paragraph_of_60_mib_of_white_space_is_written_and_does_not_abort() {
    assert!(ended_well, "the child aborted, or its assertion failed: {stdout}");
    assert!(stdout.contains("RESULT retext_huge_white_space class=saved"), "{stdout}");
    assert!(peak_of(&stdout) < 1_500_000, "peak {} KiB", peak_of(&stdout));
    eprintln!("{}", result_line(&stdout));
}

#[test]
fn a_save_of_300000_rectangles_still_saves_under_the_limit() {
    assert!(ended_well, "{stdout}");
    assert!(stdout.contains("RESULT rects_300k_saves class=saved"), "{stdout}");
    // 1.78 GB measured (beast, 2026-11-22, the test profile: 16.5 million items, the part scanned and copied, 60 MB; 1.99 GB before, for 18.2 million
    // items, release); the gate's figure, 2.82 GB at 64 bytes an item, is above it and under the cap (2.9 GB).
    assert!(peak_of(&stdout) < 2_600_000, "peak {} KiB", peak_of(&stdout));
    assert!(peak_of(&stdout) * 1_024 <= field_of(&stdout, "gate"), "peak {} KiB over the estimate {}", peak_of(&stdout), field_of(&stdout, "gate"));
    eprintln!("{}", result_line(&stdout));
}

#[test]
fn a_save_of_the_file_with_250_big_attributes_is_refused_with_a_class_and_does_not_abort() {
    assert!(ended_well, "the child aborted, or its assertion failed: {stdout}");
    assert!(stdout.contains("class=write_limit") || stdout.contains("class=out_of_memory"), "{stdout}");
    eprintln!("{}", result_line(&stdout));
}

#[test]
fn a_save_of_the_file_with_250_big_attributes_past_the_gate_never_aborts_where_memory_runs_out() {
    // With the gate open the estimate stops nothing, and the allocations behind it are what is tried. At 2.6 GB of address space the read of the
    // file again fits (it maps 2.36 GB) and the edit does not; at 3.0 GB the edit's buffers just fit (it maps 2.98 GB: 15 MB, half a percent, to spare, measured on
        assert!(ended_well, "the child aborted at {limit} KiB, or its assertion failed: {stdout}");
        assert!(stdout.contains("RESULT kept_random_250_open"), "{stdout}");
        // The case tries the allocations that fail, so at the smaller limit the save must end as the error: a save there would mean the case no longer reaches the
        // point where memory runs out, and has to be given a lower limit.
        if limit == 2_600_000 {
            assert!(stdout.contains("class=out_of_memory"), "at {limit} KiB the edit does not fit, and ends as an error of its own class: {stdout}");
        }
        eprintln!("at {limit} KiB: {}", result_line(&stdout));
    }
}

#[test]
fn a_save_of_the_file_with_100_big_attributes_is_made_or_refused_with_a_class() {
    assert!(ended_well, "the child aborted, or its assertion failed: {stdout}");
    assert!(stdout.contains("RESULT kept_random_100"), "{stdout}");
    // A save that is made peaked under what the gate said it would hold.
    if stdout.contains("class=saved") {
        assert!(
            peak_of(&stdout) * 1_024 <= field_of(&stdout, "gate"),
            "peak {} KiB over the estimate {}",
            peak_of(&stdout),
            field_of(&stdout, "gate")
        );
    }
    eprintln!("{}", result_line(&stdout));
}

#[test]
fn a_save_with_the_index_nothing_read_is_refused_before_the_file_is_read() {
    //  is the only index code outside the crate can make: with the every-budget file it carries no cost to go by, and the
    assert!(ended_well, "the child aborted, or its assertion failed: {stdout}");
    assert!(stdout.contains("class=write_mismatch"), "{stdout}");
    assert!(peak_of(&stdout) < 2_800_000, "peak {} KiB", peak_of(&stdout));
    eprintln!("{}", result_line(&stdout));
}

#[test]
#[ignore = "a measurement of a 23 MB part, run by hand under `ulimit -v`; see the module's documentation"]
fn a_save_of_a_23_mb_part_at_its_start_and_at_its_end() {
    const SHAPES: usize = 230_000;
    let bytes = rects(SHAPES);
    println!("\nPACKAGE {} bytes packed, {SHAPES} shapes", bytes.len());

    let mark = begin();
    let mut o = open_bytes(bytes);
    report("read", mark);

    for (what, id) in [("save, move of the first shape", 1u32), ("save, move of the last shape", SHAPES as u32)] {
        move_by(&mut o.doc, 0, id, 1.0, 0.0);
        let mark = begin();
        let options = WriteOptions { thumbnail: Some(PNG.to_vec()), limits: Limits::default(), ..WriteOptions::default() };
        let saved = write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &options)
            .unwrap_or_else(|e| panic!("the save did not finish: {} ({e})", e.class()));
        assert!(saved.edited, "{what}: the move is an edit");
        println!(
            "\nWORK {what}: scanned {} copied {} elements {} edits {} gate {} items {}",
            saved.work.scan_bytes,
            saved.work.bytes_copied,
            saved.work.elements_walked,
            saved.work.edits,
            saved.work.estimated_memory,
            saved.index.read_cost().items
        );
        report(what, mark);
        // The next step starts from the saved package, as a second save does.
        o.bytes = saved.bytes;
        o.index = saved.index;
    }
    // The package the last save made is read as the reader reads one (the first was read by the second save, as its original).
    let made = std::mem::take(&mut o.bytes);
    drop(o);
    assert_reads_back("a 23 MB part", &made);
}
