use super::{Preface, Source};
use crate::error::Refusal;
use crate::notes::{Notes, class};

fn lines(text: &str) -> Vec<(String, u32)> {
    let mut preface = Preface::new(text);
    let mut all = Vec::new();
    while let Some((line, number)) = preface.next_line().unwrap() {
        all.push((line.to_owned(), number));
    }
    all
}

fn cases(text: &str, class: &str) -> Vec<String> {
    let mut notes = Notes::default();
    Source::of(text).unwrap().count(&mut notes);
    notes.get(class).map(|noted| noted.cases.clone()).unwrap_or_default()
}

#[test]
fn lines_end_at_lf_cr_lf_and_cr_and_keep_their_numbers() {
    assert_eq!(lines("\u{feff}a\r\nb\rc\nd"), [("a".to_owned(), 1), ("b".to_owned(), 2), ("c".to_owned(), 3), ("d".to_owned(), 4)]);
    assert_eq!(lines("a\r\n\r\nb").len(), 3, "an empty line is a line");
}

#[test]
fn comment_lines_go_and_a_mark_in_a_line_stays() {
    assert_eq!(lines("a\n  %% b {x}\n%%\nc %% d"), [("a".to_owned(), 1), ("c %% d".to_owned(), 4)]);
}

#[test]
fn front_matter_goes_and_its_first_keys_are_kept() {
    let text = " ---  \ntitle: T\nconfig:\n  theme: forest\n# note: no\n- item: no\n---\ngraph\nA: B";
    assert_eq!(lines(text), [("graph".to_owned(), 8), ("A: B".to_owned(), 9)]);
    assert_eq!(cases(text, class::CONFIG_IGNORED), ["title", "config"]);
    assert_eq!(lines("\n---\na").len(), 3, "dashes on a later line are no front matter");
}

#[test]
fn directives_go_over_lines_and_the_rest_of_their_line_stays() {
    let text = "%%{init: {\"theme\":\"dark\"}}%%\n%%{\n  initialize: {\n}\n}%% graph LR\nA\n  %%{ wrap }%%%%{x}%%\nB";
    assert_eq!(lines(text), [(" graph LR".to_owned(), 5), ("A".to_owned(), 6), ("B".to_owned(), 8)]);
    assert_eq!(cases(text, class::DIRECTIVE_IGNORED), ["init", "initialize", "wrap", "x"]);
}

#[test]
fn what_is_opened_and_not_closed_is_refused_where_it_opens() {
    for (text, line) in [("---\ntitle: T\ngraph", 1), ("graph\n\n%%{init\nA\nB", 3)] {
        let error = Source::of(text).map(|_| ()).unwrap_err();
        assert_eq!(error.line, Some(line), "{error}");
    }
}

#[test]
fn a_refusal_names_the_line_of_the_text_as_it_was_given() {
    let source = Source::of("---\na: b\n---\n\n%% c\ngraph\r\n%% d\r\nA\rB").unwrap();
    assert_eq!((source.first_line(), source.text.as_str()), ("graph", "graph\nA\nB\n"));
    for (at, line) in [(0, 6), (6, 8), (8, 9), (1_000, 9)] {
        assert_eq!(source.placed(Refusal::syntax(at, "x")).line, Some(line), "{at}");
    }
    assert_eq!(source.placed(Refusal::too_large(0, "x".to_owned())).line, None, "a limit is the whole text's");
}
