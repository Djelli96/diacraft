use super::start;

#[test]
fn an_id_ends_before_a_blank_a_bracket_or_a_link() {
    for (text, id) in [
        ("A", "A"),
        ("A-->B", "A"),
        ("A---oB", "A"),
        ("A==>B", "A"),
        ("A-.->B", "A"),
        ("A~~~B", "A"),
        ("A<-->B", "A"),
        ("a-b --> c", "a-b"),
        ("a=b", "a=b"),
        ("a- b", "a-"),
        ("node_1.2/x?!#$%&'*+`\\[t]", "node_1.2/x?!#$%&'*+`\\"),
        ("A[text]", "A"),
        ("A(text)", "A"),
        ("A{text}", "A"),
        ("A>text]", "A"),
        ("A@{ shape: db }", "A"),
        ("A:::hot", "A"),
        ("A;", "A"),
        ("A,B", "A"),
        ("A\"", "A"),
        ("A|", "A"),
        ("größe[x]", "größe"),
        ("節点 --> x", "節点"),
        ("हिन्दी-->x", "हिन्दी"),
        ("", ""),
        (" A", ""),
        ("--> B", ""),
        ("\u{202e}A", ""),
    ] {
        assert_eq!(start(text), id, "{text}");
    }
}
