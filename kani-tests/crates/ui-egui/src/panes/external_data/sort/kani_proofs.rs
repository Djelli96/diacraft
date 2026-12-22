fn any_key() -> Key {
    match kani::any::<u8>() {
        0 => Key::Blank,
        1 => Key::Text(String::from("a")),
        2 => Key::Text(String::from("ab")),
        3 => Key::Text(String::from("b")),
        _ => Key::Number(kani::any()),
    }
}

#[kani::proof]
#[kani::unwind(4)]
fn a_blank_cell_comes_last_whichever_way() {
    let key = any_key();
    let ascending: bool = kani::any();
    assert_eq!(compare(&Key::Blank, &Key::Blank, ascending), Ordering::Equal);
    if !matches!(key, Key::Blank) {
        assert_eq!(compare(&Key::Blank, &key, ascending), Ordering::Greater);
        assert_eq!(compare(&key, &Key::Blank, ascending), Ordering::Less);
    }
    kani::cover!(matches!(key, Key::Number(_)) & !ascending, "a number before a blank, descending");
    kani::cover!(matches!(key, Key::Text(_)) & ascending, "a text before a blank, ascending");
}

#[kani::proof]
#[kani::unwind(4)]
fn the_other_way_reverses_the_order_of_values() {
    let (a, b) = (any_key(), any_key());
    kani::assume(!matches!(a, Key::Blank) & !matches!(b, Key::Blank));
    assert_eq!(compare(&a, &b, false), compare(&a, &b, true).reverse());
    kani::cover!(compare(&a, &b, true) == Ordering::Less, "a before b ascending");
    kani::cover!(compare(&a, &b, true) == Ordering::Equal, "a and b equal");
}
