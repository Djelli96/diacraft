use super::*;

fn tree(text: &str) -> El {
    diacraft_container::xml::parse(text.as_bytes()).unwrap()
}

/// **A binding made after the model's own are held is local**: one the model holds, or one that binds what the model's do, is none, and a prefix nothing binds has none.
#[test]
fn a_binding_made_after_the_models_own_are_held_is_local_unless_it_says_what_they_do() {
    let root = tree(
        r#"<a xmlns:p="urn:one" xmlns:held="urn:held"><b xmlns:p="urn:two" xmlns:q="urn:three" xmlns="urn:default"><c xmlns:p="urn:one"/></b></a>"#,
    );
    let mut names = Names::default();
    let a = names.enter(&root);
    assert!(!names.has_locals() && names.local_binding("p").is_none(), "nothing is local before the model's declarations are held");
    assert!(names.hold(), "the first call holds");
    assert!(!names.hold(), "a second call is not the one that may release");
    assert_eq!((names.local_binding("p"), names.has_locals()), (None, false), "the root's own declaration is the model's");
    let b = root.elements().next().unwrap();
    let mark_b = names.enter(b);
    assert!(names.has_locals());
    assert_eq!(names.local_binding("p"), Some("urn:two"), "rebound below the held ones");
    assert_eq!(names.local_binding("q"), Some("urn:three"));
    assert_eq!(names.local_binding(""), Some("urn:default"), "the default namespace too");
    assert_eq!(names.local_binding("held"), None, "a prefix only the model's declarations bind");
    assert_eq!(names.local_binding("nowhere"), None, "a prefix nothing binds");
    let c = b.elements().next().unwrap();
    let mark_c = names.enter(c);
    assert_eq!(names.local_binding("p"), None, "bound again to what the model's declarations bind");
    assert_eq!(names.local_binding("q"), Some("urn:three"), "what the element above still binds");
    names.leave(mark_c);
    assert_eq!(names.local_binding("p"), Some("urn:two"));
    names.leave(mark_b);
    assert_eq!((names.local_binding("p"), names.local_binding("q"), names.has_locals()), (None, None, false), "left, a binding is none");
    names.release();
    names.leave(a);
}

#[test]
fn nothing_is_local_after_release_or_in_a_walk_that_never_held() {
    let root = tree(r#"<a><b xmlns:p="urn:two"/></a>"#);
    let mut names = Names::default();
    let a = names.enter(&root);
    let b = root.elements().next().unwrap();
    let mark = names.enter(b);
    assert_eq!((names.local_binding("p"), names.has_locals()), (None, false), "a walk that never held has no local binding");
    names.leave(mark);
    assert!(names.hold());
    let mark = names.enter(b);
    assert_eq!(names.local_binding("p"), Some("urn:two"));
    names.release();
    assert_eq!((names.local_binding("p"), names.has_locals()), (None, false));
    names.leave(mark);
    names.leave(a);
}
