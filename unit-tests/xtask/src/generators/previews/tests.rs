use super::*;

#[test]
fn the_arguments_ask_for_a_write_or_a_check() {
    assert_eq!(parse(&[]), Ok(Mode::Write));
    assert_eq!(parse(&["--check"]), Ok(Mode::Check));
    for wrong in [&["--out", "dir"][..], &["--check", "--check"], &["check"], &["--write"]] {
        assert_eq!(parse(wrong), Err(USAGE.into()), "{wrong:?}");
    }
}

#[test]
fn the_generator_is_told_the_recipes_the_pictures_and_the_table() {
    let root = Path::new("/repo");
    assert_eq!(
        generator_args(root, &Mode::Write),
        [
            "previews",
            "--recipes",
            "/repo/crates/engine/src/template/previews.txt",
            "--out",
            "/repo/crates/ui-egui/previews",
            "--table",
        ]
    );
    assert_eq!(generator_args(root, &Mode::Check)[3], "--check");
}

