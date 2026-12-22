use super::*;

fn scratch(what: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("diacraft-bin-unit-{what}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn only_a_file_or_a_link_that_is_there_is_movable() {
    let dir = scratch("movable");
    let file = dir.join("plan.vsdx");
    std::fs::write(&file, b"x").unwrap();
    assert_eq!(not_movable(&file), None);
    let gone = dir.join("gone.vsdx");
    let said = not_movable(&gone).unwrap();
    assert!(said.starts_with("it is no longer in ") && said.contains(&dir.to_string_lossy().to_string()), "{said}");
    let folder = dir.join("folder.vsdx");
    std::fs::create_dir_all(&folder).unwrap();
    assert!(not_movable(&folder).unwrap().contains("folder"), "a folder is never moved");
    #[cfg(unix)]
    {
        let link = dir.join("link.vsdx");
        std::os::unix::fs::symlink(&folder, &link).unwrap();
        assert_eq!(not_movable(&link), None, "a link moves, and what it leads to stays");
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_words_show_a_name_and_a_folder_with_no_control_character() {
    let path = Path::new("/tmp/a\u{7}b/pl\u{1b}an.vsdx");
    assert!(!name_of(path).chars().any(char::is_control), "{}", name_of(path));
    assert!(!folder_of(path).chars().any(char::is_control), "{}", folder_of(path));
    assert!(name_of(path).contains("pl") && name_of(path).ends_with("an.vsdx"));
}

#[test]
fn paths_are_compared_as_the_list_compares_them() {
    assert!(same_path(Path::new("/a/plan.vsdx"), Path::new("/a/plan.vsdx")));
    assert!(!same_path(Path::new("/a/plan.vsdx"), Path::new("/b/plan.vsdx")));
    let case_blind = same_path(Path::new("/a/Plan.vsdx"), Path::new("/a/plan.VSDX"));
    assert_eq!(case_blind, cfg!(any(target_os = "windows", target_os = "macos")));
}

#[test]
fn the_bin_has_the_platforms_name() {
    let name = platform_bin_name();
    assert!(name == "Trash" || name == "Recycle Bin", "{name}");
}
