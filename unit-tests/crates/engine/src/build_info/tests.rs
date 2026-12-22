use serde_json::json;

use super::*;
use crate::Session;

#[test]
fn a_build_that_says_nothing_is_unknown_and_the_last_resort_year() {
    assert_eq!(BuildInfo::default(), BuildInfo { git: "unknown".to_owned(), year: "2026".to_owned() });
    assert_eq!(BuildInfo::new("", "  "), BuildInfo::default(), "a text that is empty is the default");
}

#[test]
fn a_text_is_trimmed_escaped_and_cut_short() {
    assert_eq!(BuildInfo::new(" v1.2.3-4-gabc1234 \n", "2031").git, "v1.2.3-4-gabc1234");
    let nasty = BuildInfo::new("v1\u{1b}[2J\u{202e}", "20\n31");
    assert!(!nasty.git.contains('\u{1b}') && !nasty.git.contains('\u{202e}'), "{:?}", nasty.git);
    assert!(!nasty.year.contains('\n'), "{:?}", nasty.year);
    assert!(
        BuildInfo::new(&"x".repeat(5000), "2026").git.chars().count() <= MAX_CHARS + 1,
        "the characters, and the ellipsis that says there were more"
    );
}

/// The one test of the library's own test binary that sets the build (the process-wide cell is set once): `app.version` then answers it, to the command line
/// and the MCP server alike, and the first call is the one that counts.
#[test]
fn app_version_answers_what_the_application_set_and_the_first_call_wins() {
    assert!(set(BuildInfo::new("v9.8.7-12-gabc1234", "2031")), "the first call sets it");
    assert!(!set(BuildInfo::new("v0.0.1", "1999")), "a later call changes nothing");
    assert_eq!(get(), BuildInfo { git: "v9.8.7-12-gabc1234".to_owned(), year: "2031".to_owned() });
    let mut session = Session::new();
    let answer = session.execute("app.version", &json!({})).expect("app.version runs with no document");
    assert_eq!(answer, json!({"app": "diacraft", "version": env!("CARGO_PKG_VERSION"), "git": "v9.8.7-12-gabc1234", "year": "2031"}));
}
