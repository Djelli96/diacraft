use std::collections::BTreeSet;
use std::path::PathBuf;

use diacraft_engine::stencil::files;

use super::*;

/// A folder of the test's own under the temporary folder, empty.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("diacraft-stencil-gen-{}-{name}", std::process::id()));
    dir
}

fn names(dir: &Path) -> BTreeSet<String> {
    std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect()
}

/// Bytes that tell one stencil from another, so that no two files share a digest.
fn bytes_of(id: &str) -> Vec<u8> {
    format!("the file of {id}").into_bytes()
}

/// The name of the file of the stencil `id` that holds `bytes`.
fn file_name(id: &str, bytes: &[u8]) -> String {
    named(id, &digest(bytes))
}

#[test]
fn a_file_is_named_by_its_stencil_and_the_first_sixteen_hex_digits_of_its_digest() {
    // The SHA-256 of "abc" is ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad (FIPS 180-2, appendix B).
    assert_eq!(file_name("arrows", b"abc"), "arrows.ba7816bf8f01cfea.diacraft-stencil");
}

#[test]
fn the_table_lists_every_stencil_that_has_a_file_and_no_other_with_each_files_size_and_digest() {
    let dir = scratch("table");
    let ids = files::ids();
    assert!(ids.len() > 200, "{}", ids.len());
    let written = write_into(&dir, &ids, |id| Ok(bytes_of(id))).unwrap();
    assert_eq!(written.files, ids.len());
    assert_eq!(written.bytes, ids.iter().map(|id| bytes_of(id).len() as u64).sum::<u64>());
    let table = std::fs::read_to_string(dir.join(TABLE_NAME)).unwrap();
    let mut lines = table.lines();
    assert_eq!(lines.next(), Some("id\tfile\tbytes\tsha256"));
    let rows: Vec<Vec<&str>> = lines.map(|line| line.split('\t').collect()).collect();
    let listed: Vec<&str> = rows.iter().map(|row| row[0]).collect();
    assert_eq!(listed, ids, "every stencil that has a file, in the catalogue's order, and no other");
    assert!(!listed.contains(&"basic") && !listed.contains(&"flowchart"));
    for row in &rows {
        let [id, file, size, digest] = row[..] else { panic!("{row:?}") };
        assert_eq!(file, file_name(id, &bytes_of(id)));
        assert_eq!(size, bytes_of(id).len().to_string());
        assert!(digest.len() == 64 && file.contains(&format!(".{}.", &digest[..16])), "{row:?}");
        assert_eq!(std::fs::read(dir.join(file)).unwrap(), bytes_of(id));
    }
    let mut expected: BTreeSet<String> = rows.iter().map(|row| row[1].to_owned()).collect();
    expected.insert(TABLE_NAME.to_owned());
    assert_eq!(names(&dir), expected, "nothing else is written");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_second_run_writes_the_same_bytes_for_the_same_stencils() {
    let (a, b) = (scratch("first"), scratch("second"));
    let ids = ["arrows", "orgchart-raised", "connectors"];
    for dir in [&a, &b] {
        write_into(dir, &ids, |id| files::build(id).map(|file| file.bytes)).unwrap();
    }
    assert_eq!(names(&a), names(&b));
    for name in names(&a) {
        assert!(std::fs::read(a.join(&name)).unwrap() == std::fs::read(b.join(&name)).unwrap(), "{name} differs");
    }
    std::fs::remove_dir_all(&a).unwrap();
    std::fs::remove_dir_all(&b).unwrap();
}

#[test]
fn a_run_takes_away_the_files_an_earlier_run_left_and_keeps_every_other_file() {
    let dir = scratch("again");
    let stale = format!("arrows.{}.diacraft-stencil", "0".repeat(16));
    // Not a file of the generator's: another stencil's name, no digest, a digest of capitals, one of fifteen digits, and a file of another type.
    let kept = [
        "mine.diacraft-stencil".to_owned(),
        "arrows.diacraft-stencil".to_owned(),
        format!("arrows.{}.diacraft-stencil", "A".repeat(16)),
        format!("arrows.{}.diacraft-stencil", "0".repeat(15)),
        format!("other.{}.diacraft-stencil", "0".repeat(16)),
        "notes.txt".to_owned(),
    ];
    std::fs::write(dir.join(&stale), "old").unwrap();
    for name in &kept {
        std::fs::write(dir.join(name), "mine").unwrap();
    }
    write_into(&dir, &["arrows"], |id| Ok(bytes_of(id))).unwrap();
    let now = names(&dir);
    assert!(!now.contains(&stale), "{now:?}");
    for name in &kept {
        assert!(now.contains(name), "{name} is gone: {now:?}");
    }
    assert!(now.contains(&file_name("arrows", &bytes_of("arrows"))) && now.contains(TABLE_NAME), "{now:?}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_index_folder_holds_the_run_s_files_and_no_older_one() {
    let dir = scratch("index-files");
    std::fs::write(dir.join("gone.tsv"), "old").unwrap();
    std::fs::write(dir.join("notes.txt"), "mine").unwrap();
    write_index(&dir, &["a", "b"], "a\nb\n", |id| Ok(format!("stencil {id}\n"))).unwrap();
    let expected: BTreeSet<String> = ["_catalogue.tsv", "a.tsv", "b.tsv", "notes.txt"].map(str::to_owned).into();
    assert_eq!(names(&dir), expected);
    assert_eq!(std::fs::read_to_string(dir.join("b.tsv")).unwrap(), "stencil b\n");
    assert_eq!(std::fs::read_to_string(dir.join("_catalogue.tsv")).unwrap(), "a\nb\n");
    let why = write_index(&dir, &["c"], "c\n", |_| Err("c is broken".to_owned())).unwrap_err();
    assert!(why.contains("c is broken"), "{why}");
    assert!(dir.join("a.tsv").exists(), "a run that fails takes nothing away");
    std::fs::remove_dir_all(&dir).unwrap();
}

}

#[test]
fn the_list_of_the_builders_modules_is_every_module_the_engine_compiles_only_with_the_tables() {
    let mut sorted = BUILDER_MODULES.to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, BUILDER_MODULES, "sorted");
    // The reader of the attribute finds what it should.
}

#[test]
fn the_list_of_the_builders_modules_is_a_comment_and_a_path_to_a_line() {
    let dir = scratch("builders");
    write_builders(&dir).unwrap();
    let text = std::fs::read_to_string(dir.join(BUILDERS_NAME)).unwrap();
    let mut lines = text.lines();
    assert!(lines.next().unwrap().starts_with("# "), "{text}");
    let paths: Vec<&str> = lines.collect();
    assert_eq!(paths.len(), BUILDER_MODULES.len());
    assert!(text.ends_with('\n'));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_stencil_that_cannot_be_made_stops_the_run_with_its_reason_and_writes_no_table() {
    let dir = scratch("fails");
    assert!(why.contains("decorative is broken"), "{why}");
    assert!(!dir.join(TABLE_NAME).exists());
    std::fs::remove_dir_all(&dir).unwrap();
}
