#![allow(clippy::unwrap_used)]

use super::*;

#[test]
fn scoped_defaults_chains_sets_and_quoted_labels_are_read() {
    let graph = read(
        br#"digraph "map" {
            rankdir=LR
            node [shape=ellipse]
            edge [color=blue]
            a [label=<<B>A &amp; B</B>>]
            subgraph cluster_ex { node [shape=box]; b; c; }
            a:p:e -> { b c } -> d [label="calls " + "twice"]
        }"#,
        MAX_INPUT,
    )
    .unwrap();
    assert!(graph.directed);
    assert_eq!(graph.attributes.get("rankdir").map(String::as_str), Some("LR"));
    assert_eq!(graph.clusters, 1);
    assert_eq!(graph.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["a", "b", "c", "d"]);
    assert_eq!(graph.nodes[0].attributes.get("label").map(String::as_str), Some("A & B"));
    assert_eq!(graph.nodes[1].attributes.get("shape").map(String::as_str), Some("box"));
    assert_eq!(graph.nodes[3].attributes.get("shape").map(String::as_str), Some("ellipse"));
    assert_eq!(graph.edges.iter().map(|e| (e.from, e.to)).collect::<Vec<_>>(), [(0, 1), (0, 2), (1, 3), (2, 3)]);
    assert!(graph.edges.iter().all(|e| e.attributes.get("label").map(String::as_str) == Some("calls twice")));
}

#[test]
fn strict_undirected_edges_are_deduplicated_and_explicit_attributes_update() {
    let graph = read(b"strict graph { a -- b [color=red]; b -- a [label=renamed]; }", MAX_INPUT).unwrap();
    assert!(!graph.directed);
    assert_eq!(graph.edges.len(), 1);
    assert_eq!(graph.edges[0].attributes.get("color").map(String::as_str), Some("red"));
    assert_eq!(graph.edges[0].attributes.get("label").map(String::as_str), Some("renamed"));
}

#[test]
fn node_lists_expand_and_html_ids_and_comments_do_not_hide_nodes() {
    let graph = read(br#"digraph { a,b -> c,d [label=<<!-- x > y --><B>go</B>>]; <a> -> <<B>a</B>>; }"#, MAX_INPUT).unwrap();
    assert_eq!(graph.nodes.len(), 5);
    assert_eq!(graph.edges.len(), 5);
    assert_eq!(graph.edges.iter().filter(|e| e.attributes.get("label").is_some_and(|s| s == "go")).count(), 4);
    let edge = graph.edges.last().unwrap();
    assert_ne!(edge.from, edge.to);
}

#[test]
fn repeated_subgraphs_expand_both_edge_operands_from_their_current_members() {
    let graph = read(
        br#"digraph {
            subgraph s { a }
            subgraph s { b } -> c
            d -> subgraph "s" { a; e }
        }"#,
        MAX_INPUT,
    )
    .unwrap();
    assert_eq!(graph.edges.iter().map(|e| (e.from, e.to)).collect::<Vec<_>>(), [(0, 2), (1, 2), (3, 0), (3, 1), (3, 4)]);
}

#[test]
fn reopening_a_subgraph_charges_the_full_membership_only_for_edge_operands() {
    use std::fmt::Write;

    let mut input = String::from("digraph {");
    for id in 0..1_700 {
        writeln!(input, "subgraph s {{ n{id} }}").unwrap();
    }
    input.push_str("subgraph s {} -> z }");
    let graph = read(input.as_bytes(), MAX_MEMORY).unwrap();
    assert_eq!(graph.edges.len(), 1_700);
    assert!(graph.edges.iter().enumerate().all(|(id, edge)| (edge.from, edge.to) == (id, 1_700)));
}

#[test]
fn subgraph_names_and_defaults_belong_to_their_parent() {
    let graph = read(
        br#"digraph {
            subgraph outer { subgraph cluster_s { node [color=blue]; a } }
            subgraph other { subgraph cluster_s { b } -> c }
            subgraph outer { subgraph cluster_s { d } -> e }
        }"#,
        MAX_INPUT,
    )
    .unwrap();
    assert_eq!(graph.edges.iter().map(|e| (e.from, e.to)).collect::<Vec<_>>(), [(1, 2), (0, 4), (3, 4)]);
    assert_eq!(graph.clusters, 2);
    assert!(!graph.nodes[1].attributes.contains_key("color"));
    assert_eq!(graph.nodes[3].attributes.get("color").map(String::as_str), Some("blue"));
}

#[test]
fn the_first_token_lookahead_and_concatenation_are_charged_before_use() {
    // Leave room for the input and already read tokens, but not the next allocation.
    for (input, room) in [
        ("graph {}", 0),
        ("graph {} trailing", 5),
        ("graph {} <trailing>", 5),
        (r#"graph {} "trailing""#, 5),
        (r#"graph "abcdefgh" + "ijklmnop" + {}"#, 5 + 8 + 8),
    ] {
        let err = read(input.as_bytes(), input.len() + room).unwrap_err();
        assert!(err.to_string().contains("memory budget"), "{input}: {err}");
    }
}

#[test]
fn quoted_tokens_respect_the_decoded_byte_limit_across_escapes_and_concatenation() {
    let prefix = "x".repeat(MAX_TEXT - 3);
    let input = format!(r#"graph {{ "{prefix}\"" + "é" }}"#);
    let graph = read(input.as_bytes(), MAX_INPUT).unwrap();
    assert_eq!(graph.nodes[0].name, format!("{prefix}\"é"));
    let over = format!(r#"graph {{ "{prefix}\é!" }}"#);
    assert!(read(over.as_bytes(), MAX_INPUT).unwrap_err().to_string().contains("quoted string is too long"));
    let over = format!(r#"graph {{ "{prefix}\"" + "é!" }}"#);
    assert!(read(over.as_bytes(), MAX_INPUT).unwrap_err().to_string().contains("concatenated string is too long"));
}

#[test]
fn hostile_inputs_are_refused_with_the_reason() {
    let deep = format!("graph {{ {} {} }}", "{".repeat(MAX_DEPTH + 1), "}".repeat(MAX_DEPTH + 1));
    let long = format!("graph {{ {} }}", "x".repeat(MAX_TEXT + 1));
    for (input, message) in [(deep.as_bytes(), "nested"), (long.as_bytes(), "too long"), (b"graph { a -> b }", "edge operator")] {
        assert!(read(input, MAX_INPUT).unwrap_err().to_string().contains(message));
    }
    assert!(read(b"graph { a; b; }", 10).unwrap_err().to_string().contains("budget"));
}
