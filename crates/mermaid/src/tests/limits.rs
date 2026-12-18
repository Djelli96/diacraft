//! The limits: what is at one is read, and what is past it is refused or cut.

use super::{chart, noted, pairs, refused};
use crate::ErrorKind;
use crate::draft::joined;
use crate::limits::{
    MAX_CLASSES, MAX_DEPTH, MAX_FILE_BYTES, MAX_ID_CHARS, MAX_LABEL_CHARS, MAX_LINKS, MAX_LIST_BYTES, MAX_NODES, MAX_STATEMENTS, MAX_SUBGRAPHS,
};

/// Reads `at`, and is refused `past` in words that hold `words`.
fn holds(at: &str, past: &str, words: &str) {
    chart(at);
    let error = refused(past);
    assert_eq!((error.kind.clone(), error.line), (ErrorKind::TooLarge, None), "{error}");
    assert!(error.words.contains(words), "{error}");
}

fn lines(head: &str, count: usize, line: impl Fn(usize) -> String) -> String {
    (0..count).fold(head.to_owned(), |text, at| text + "\n" + &line(at))
}

#[test]
fn nodes_links_statements_and_classes_have_a_most() {
    let nodes = |count| lines("graph", count, |at| format!("n{at}"));
    holds(&nodes(MAX_NODES), &nodes(MAX_NODES + 1), "10000 nodes");
    let links = |count| lines("graph", count, |_| "a-->b".to_owned());
    holds(&links(MAX_LINKS), &links(MAX_LINKS + 1), "10000 links");
    let statements = |count| lines("graph", count, |_| "a".to_owned());
    holds(&statements(MAX_STATEMENTS), &statements(MAX_STATEMENTS + 1), "65536 statements");
    let classes = |count| lines("graph", count, |at| format!("classDef c{at} fill:red"));
    holds(&classes(MAX_CLASSES), &classes(MAX_CLASSES + 1), "4096 classes");
}

#[test]
fn subgraphs_have_a_most_and_a_depth() {
    let nested = |count: usize| lines("graph", count, |at| format!("subgraph s{at}")) + "\nx" + &"\nend".repeat(count);
    holds(&nested(MAX_DEPTH), &nested(MAX_DEPTH + 1), "32 levels");
    assert_eq!(refused(&nested(70)).kind, ErrorKind::TooLarge);
    let many = |count| lines("graph", count, |at| format!("subgraph s{at}\nend"));
    holds(&many(MAX_SUBGRAPHS), &many(MAX_SUBGRAPHS + 1), "1024 subgraphs");
}

#[test]
fn an_id_and_a_list_have_a_most() {
    let id = |count| format!("graph\n{}", "é".repeat(count));
    holds(&id(MAX_ID_CHARS), &id(MAX_ID_CHARS + 1), "1024 characters");
    // The name of a class is as short: one statement may give it to every node there is.
    for statement in ["class A,B ", "classDef "] {
        let class = |count| format!("graph\nA\nB\n{statement}{}{}", "c".repeat(count), if statement == "classDef " { " fill:red" } else { "" });
        holds(&class(MAX_ID_CHARS), &class(MAX_ID_CHARS + 1), "1024 characters");
    }
    let listed = |count| format!("graph\nclass {},B c", "a".repeat(count));
    holds(&listed(MAX_ID_CHARS), &listed(MAX_ID_CHARS + 1), "1024 characters");
    let list = |count| format!("graph\nstyle A {}", "x".repeat(count));
    holds(&list(MAX_LIST_BYTES), &list(MAX_LIST_BYTES + 1), "32768 bytes");
}

#[test]
fn a_long_label_is_cut() {
    let chart = chart(&format!("flowchart LR\nA[\"{}\"]", "x".repeat(20_000)));
    assert_eq!(chart.nodes[0].label, "x".repeat(MAX_LABEL_CHARS));
    assert_eq!(noted(&chart, "mermaid_label_cut"), (1, vec!["A".to_owned()]));
}

#[test]
fn the_links_of_a_statement_are_counted_before_one_is_made() {
    let side = |name: &str, count| (1..=count).map(|at| format!("{name}{at}")).collect::<Vec<_>>().join(" & ");
    let error = refused(&format!("flowchart LR\n{} --> {}", side("A", 200), side("B", 200)));
    assert!(error.words.contains("links"), "{error}");
    let chart = chart(&format!("flowchart LR\n{} --> {}", side("A", 20), side("B", 25)));
    assert_eq!((chart.nodes.len(), pairs(&chart).len()), (45, 500));
    assert_eq!((joined(0, 100, 100), joined(1, 100, 100), joined(0, usize::MAX, 2)), (Some(MAX_LINKS), None, None));
}

#[test]
fn a_text_of_five_hundred_links_is_read_and_one_too_large_is_not() {
    let chart = chart(&lines("flowchart TB", 500, |at| format!("n{at} --> n{}", at + 1)));
    assert_eq!((chart.nodes.len(), chart.links.len()), (501, 500));
    let text = format!("graph\nA\n%%{}", "x".repeat(MAX_FILE_BYTES));
    holds(&text[..MAX_FILE_BYTES], &text, "1024 KiB");
}

/// A label that many links share is worked out once, and each character that shows nothing is passed once.
#[test]
fn links_made_by_one_statement_share_their_label() {
    let side = |name: &str| (0..100).map(|at| format!("{name}{at}")).collect::<Vec<_>>().join(" & ");
    let chart = chart(&format!("graph\n{} -- \"{}x\" --> {}", side("a"), "\u{1}".repeat(500_000), side("b")));
    let first = &chart.links[0].label;
    assert_eq!((chart.links.len(), &**first), (MAX_LINKS, "x"));
    assert!(chart.links.iter().all(|link| std::sync::Arc::ptr_eq(&link.label, first)));
}
