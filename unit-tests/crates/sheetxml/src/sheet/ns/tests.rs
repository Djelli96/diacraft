use super::*;

#[derive(Clone, Copy, Default)]
struct Anything;

impl Vocabulary for Anything {
    fn reads(self, _uri: Option<&str>) -> bool {
        true
    }
}

fn declaring(prefix: &str, uri: &str) -> El {
    El { name: "x:e".to_owned(), attrs: vec![(format!("xmlns:{prefix}"), uri.to_owned())], children: Vec::new() }
}

/// How many prefixes the open frames are listed under, and how many frames in all.
fn listed(scope: &Scope<Anything>) -> (usize, usize) {
    let declared = scope.frame.shared.declared.borrow();
    (declared.len(), declared.values().map(Declarers::len).sum())
}

#[test]
fn a_frame_that_closes_leaves_no_entry_for_its_prefixes_and_no_empty_list() {
    // A part of a million distinct prefixes, each declared by an element that closes, must not leave a million entries (or a million empty lists).
    let root = Scope::<Anything>::empty();
    assert_eq!(listed(&root), (0, 0));
    {
        let outer = root.enter(&declaring("a", "urn:a"));
        assert_eq!(listed(&outer), (1, 1));
        {
            let inner = outer.enter(&declaring("a", "urn:a2"));
            let other = inner.enter(&declaring("b", "urn:b"));
            assert_eq!(listed(&other), (2, 3));
        }
        assert_eq!(listed(&outer), (1, 1), "the two inner frames are out of the list, and the prefix only they declared is out of the table");
    }
    assert_eq!(listed(&root), (0, 0));
    for i in 0..1_000 {
        let _closed = root.enter(&declaring(&format!("p{i}"), "urn:p"));
    }
    assert_eq!(listed(&root), (0, 0));
}

#[test]
fn a_frame_that_declares_no_prefix_is_never_listed() {
    // A default namespace is no prefix: the frame is made, and nothing is listed under any name for it.
    let root = Scope::<Anything>::empty();
    let default = El { name: "e".to_owned(), attrs: vec![("xmlns".to_owned(), "urn:d".to_owned())], children: Vec::new() };
    let inside = root.enter(&default);
    assert_eq!(listed(&inside), (0, 0));
}

/// What a frame keeps under the prefixes asked of it: the number of answers, and the bytes of the keys.
fn kept_answers(scope: &Scope<Anything>) -> (usize, usize) {
    let asked = scope.frame.asked.borrow();
    (asked.len(), asked.keys().map(String::len).sum())
}

#[test]
fn a_frame_keeps_no_answer_under_a_prefix_longer_than_the_most_a_key_may_be() {
    // A prefix may be a mebibyte long and a frame kept eight of them, uncharged (sixteen frames, 137 MiB).
    let root = Scope::<Anything>::empty();
    let long = "p".repeat(ASKED_KEY_MAX + 1);
    let outer = root.enter(&declaring(&long, "urn:long"));
    let inner = outer.enter(&declaring("q", "urn:q"));
    // Asked of the frame that declares it, and of one below: found, and kept under no key.
    assert_eq!(outer.bound(&long).as_deref(), Some("urn:long"));
    assert_eq!(inner.bound(&long).as_deref(), Some("urn:long"));
    assert_eq!(kept_answers(&outer), (0, 0));
    assert_eq!(kept_answers(&inner), (0, 0));
    // An unbound one is no more kept (it never was).
    assert_eq!(inner.bound(&"z".repeat(1 << 20)), None);
    assert_eq!(kept_answers(&inner), (0, 0));
}

#[test]
fn a_frame_keeps_the_answer_under_a_prefix_of_exactly_the_most_a_key_may_be() {
    let root = Scope::<Anything>::empty();
    let longest = "p".repeat(ASKED_KEY_MAX);
    let outer = root.enter(&declaring(&longest, "urn:long"));
    let inner = outer.enter(&declaring("q", "urn:q"));
    assert_eq!(inner.bound(&longest).as_deref(), Some("urn:long"));
    assert_eq!(kept_answers(&inner), (1, ASKED_KEY_MAX));
}

#[test]
fn a_frame_keeps_the_answers_of_the_first_eight_prefixes_asked_of_it_and_no_more() {
    let root = Scope::<Anything>::empty();
    let outer = root.enter(&many);
    let busy = outer.enter(&declaring("busy", "urn:busy"));
    for i in 0..ASKED_MAX + 4 {
        assert_eq!(busy.bound(&format!("w{i}")).as_deref(), Some("urn:w"));
    }
    assert_eq!(kept_answers(&busy).0, ASKED_MAX);
}

#[test]
fn each_frame_has_an_id_of_its_own() {
    let root = Scope::<Anything>::empty();
    let first = root.enter(&declaring("a", "urn:a"));
    let second = root.enter(&declaring("b", "urn:b"));
    let third = first.enter(&declaring("c", "urn:c"));
    let ids = [root.frame.id, first.frame.id, second.frame.id, third.frame.id];
    for (i, a) in ids.iter().enumerate() {
        for b in ids.iter().skip(i + 1) {
            assert_ne!(a, b, "{ids:?}");
        }
    }
}
