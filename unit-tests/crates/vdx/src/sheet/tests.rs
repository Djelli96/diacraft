use super::*;
use diacraft_container::xml::parse;

fn key(xml: &str, keying: Keying, before: u32, first: u32) -> (String, Option<String>) {
    let el = parse(xml.as_bytes()).unwrap();
    let (key, local) = row_key(&el, keying, before, first);
    let key = match key {
        Key::Named(name) => name.into_owned(),
        Key::Ix(ix) => format!("#{ix}"),
    };
    (key, local.map(str::to_owned))
}

/// Which of its attributes names a row, by how the rows of its section are named.
#[test]
fn a_row_is_named_by_its_universal_name_its_name_or_its_number() {
    let named = |xml: &str| key(xml, Keying::Named, 4, 0);
    assert_eq!(named("<Prop NameU='Cost' Name='Kosten' ID='7' IX='2'/>"), ("Cost".to_owned(), Some("Kosten".to_owned())));
    assert_eq!(named("<Prop NameU='Cost' Name='Cost'/>"), ("Cost".to_owned(), None));
    assert_eq!(named("<Prop Name='Kosten'/>"), ("Kosten".to_owned(), None));
    assert_eq!(named("<Prop ID='7'/>"), ("Row_7".to_owned(), None));
    assert_eq!(named("<Prop NameU='' ID='7' IX='2'/>"), ("Row_7".to_owned(), None));
    assert_eq!(named("<Act IX='2'/>"), ("#2".to_owned(), None));
    assert_eq!(named("<Act/>"), ("#4".to_owned(), None));
}

#[test]
fn a_numbered_row_takes_its_index_or_the_count_of_the_rows_before_it() {
    let indexed = |xml: &str| key(xml, Keying::Indexed, 1, 0).0;
    assert_eq!(indexed("<Scratch IX='4000000000'/>"), "#4000000000");
    assert_eq!(indexed("<Scratch/>"), "#1");
    assert_eq!(indexed("<Scratch NameU='x' ID='9'/>"), "#1", "a name means nothing here");
    assert_eq!(key("<LineTo/>", Keying::Indexed, 1, 1).0, "#2", "a geometry's rows start at 1");
    assert_eq!(key("<LineTo/>", Keying::Indexed, u32::MAX, 1).0, "#4294967295", "no overflow");
    let either = |xml: &str| key(xml, Keying::Either, 3, 0).0;
    assert_eq!(either("<Connection IX='0' ID='5'/>"), "#0");
    assert_eq!(either("<Connection ID='5'/>"), "Row_5");
    assert_eq!(either("<Connection NameU='top' IX='0'/>"), "top");
    assert_eq!(either("<Connection/>"), "#3");
}

#[test]
fn a_tab_stop_s_cells_are_numbered_by_the_stop() {
    assert_eq!(tab_cell("Position", 0).as_deref(), Some("Position0"));
    assert_eq!(tab_cell("Alignment", u32::MAX).as_deref(), Some("Alignment4294967295"));
    assert_eq!(tab_cell("Leader", 1), None);
}

#[test]
fn a_cell_is_found_in_a_place_of_any_size() {
    let el = El::default();
    let mut cells = Cells::default();
    for n in 0..100 {
        let name = format!("Position{n}");
        assert_eq!(cells.place(&name), None, "{name}");
        cells.push(Cow::Owned(name.clone()), &el);
        assert_eq!(cells.place(&name), Some(n), "{name}");
        assert_eq!(cells.place("Position0"), Some(0));
    }
}
