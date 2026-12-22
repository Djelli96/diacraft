use super::*;

#[test]
fn the_index_says_each_file_by_its_name_size_and_digest_and_which_part_each_master_reads() {
    let dir = std::env::temp_dir().join(format!("diacraft-stencil-gen-{}-index-run", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let written = generate(&dir, &["arrows"], &["basic", "arrows"]).unwrap();
    let facts = &written.facts["arrows"];
    let index = dir.join(output::INDEX_FOLDER);
    let arrows = std::fs::read_to_string(index.join("arrows.tsv")).unwrap();
    assert!(arrows.contains(&format!("\nfile\t{}\t{}\t{}\n", facts.name, facts.bytes, facts.sha256)), "{arrows}");
    assert_eq!(std::fs::metadata(dir.join(&facts.name)).unwrap().len(), facts.bytes);
    assert!(arrows.contains("\npart\tarrows.simple\t"), "{arrows}");
    let basic = std::fs::read_to_string(index.join("basic.tsv")).unwrap();
    assert!(basic.starts_with("# ") && basic.contains("\nstencil\tbasic\t"), "{basic}");
    assert!(!basic.contains("\nfile\t") && !basic.contains("\npart\t"), "the basic set has no file");
    let order = std::fs::read_to_string(index.join("_catalogue.tsv")).unwrap();
    assert!(order.contains("\nbasic\n") && order.contains("\narrows\n"), "{order}");
    assert_eq!(
        std::fs::read_to_string(dir.join(output::BUILDERS_NAME)).unwrap(),
        output::builders_text(),
        "the list of the builders' modules is beside the files"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_arguments_name_one_folder_and_nothing_else() {
    let args = |list: &[&str]| list.iter().map(OsString::from).collect::<Vec<_>>();
    assert_eq!(folder(&args(&["--out", "here"])).unwrap(), PathBuf::from("here"));
    for wrong in [&[][..], &["--out"], &["here"], &["--out", ""], &["--out", "a", "b"], &["--check", "a"]] {
        assert_eq!(folder(&args(wrong)).unwrap_err(), USAGE, "{wrong:?}");
    }
}
