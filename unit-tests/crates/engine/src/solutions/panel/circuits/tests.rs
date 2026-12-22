use super::*;

#[test]
fn a_label_says_the_spaces_and_the_name() {
    let circuit = |spaces: &[u32], breakers: usize| Circuit { spaces: spaces.to_vec(), breakers };
    assert_eq!(label("Studio", Some(&circuit(&[5, 7], 1))).0, "Spaces 5 and 7 \u{b7} Studio");
    assert_eq!(label("Kitchen", Some(&circuit(&[3, 9], 2))).0, "Spaces 3 and 9 \u{b7} Kitchen (2 breakers)");
    assert_eq!(label("Porch", Some(&circuit(&[1], 1))), ("Space 1 \u{b7} Porch".to_owned(), "1".to_owned()));
    assert_eq!(label("Shed", Some(&circuit(&[], 1))), ("No space \u{b7} Shed".to_owned(), String::new()));
    assert_eq!(label("Garage", None).0, "no breaker with this name");
    assert_eq!(label("", None), (String::new(), String::new()));
}
