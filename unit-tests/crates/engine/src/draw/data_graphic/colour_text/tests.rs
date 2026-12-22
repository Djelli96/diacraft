use super::super::definition::ItemType;
use super::*;

const OFF: &str = "Theme(RGB(191, 64, 64))";
const ON: &str = "Theme(RGB(191, 159, 64))";

fn unique(value: &str, fill: &str) -> Assignment {
    Assignment { matches: Matches::Value(value.to_owned()), fill: fill.to_owned(), text_color: None }
}

fn range(from: &str, to: &str, fill: &str) -> Assignment {
    Assignment { matches: Matches::Range { from: from.to_owned(), to: to.to_owned() }, fill: fill.to_owned(), text_color: None }
}

fn colours() -> String {
    format!("2'{{Status}}'AD0('Off','{OFF}',u)('On','{ON}',u)R0")
}

fn ranges_text() -> String {
    format!("1'{{Progress}}'0R0('52.5','70',u,u)('35','52.5',u,u)('0','35','RGB(255,128,0)','RGB(0,112,192)')D0('21','{OFF}',u)")
}

#[test]
fn the_text_of_unique_values_is_read_part_by_part_and_written_back_the_same() {
    let read = parse(&colours()).expect("read whole");
    assert_eq!((read.number, read.field.as_str(), read.character, read.method), (2, "{Status}", TEXT_FIELD, ColoringMethod::Unique));
    assert_eq!(read.rows, [unique("Off", OFF), unique("On", ON)]);
    assert!(read.other.is_empty());
    let mut item = Item::new(ItemType::ColorByValue, "{Status}");
    item.number = 2;
    item.assignments = read.rows;
    assert_eq!(write(&item, TEXT_FIELD), Some(colours()));
}

#[test]
fn the_text_of_ranges_has_its_table_first_and_the_other_table_after_it() {
    let read = parse(&ranges_text()).expect("read whole");
    assert_eq!((read.character, read.method), (NUMBER_FIELD, ColoringMethod::Range));
    let mut orange = range("0", "35", "#ff8000");
    orange.text_color = Some("#0070c0".to_owned());
    assert_eq!(read.rows, [range("52.5", "70", ""), range("35", "52.5", ""), orange]);
    assert_eq!(read.other, [unique("21", OFF)]);
    let mut item = Item::new(ItemType::ColorByValue, "{Progress}");
    item.number = 1;
    item.coloring = ColoringMethod::Range;
    item.assignments = read.rows;
    item.other_assignments = read.other;
    assert_eq!(write(&item, NUMBER_FIELD), Some(ranges_text()));
}

#[test]
fn both_table_orders_and_spaces_after_commas_are_read() {
    let spaced = "1'{Progress}'0D0('21', 'Theme(RGB(191, 64, 64))', u)R0('0', '70', 'RGB(1, 2, 3)', u)";
    let read = parse(spaced).expect("read whole");
    assert_eq!(read.method, ColoringMethod::Unique);
    assert_eq!(read.rows, [unique("21", OFF)]);
    assert_eq!(read.other, [range("0", "70", "#010203")]);
}

#[test]
fn a_picked_colour_is_written_as_the_rgb_colour_of_its_value_and_a_word_of_the_commands_has_no_such_text() {
    let mut item = Item::new(ItemType::ColorByValue, "{Status}");
    item.number = 1;
    item.assignments = vec![unique("On", "#0a141e"), unique("Off", ON), unique("Away", "")];
    item.assignments[0].text_color = Some("#00b050".to_owned());
    item.assignments[1].text_color = Some("default".to_owned());
    assert_eq!(write(&item, TEXT_FIELD), Some(format!("1'{{Status}}'AD0('On','RGB(10,20,30)','RGB(0,176,80)')('Off','{ON}',u)('Away',u,u)R0")));
    item.assignments[1].fill = "theme:accent1".to_owned();
    assert_eq!(write(&item, TEXT_FIELD), None, "a colour of the theme follows the theme: DiaCraft's own rows hold it");
}

#[test]
fn a_text_that_is_not_in_the_form_is_not_read_whole() {
    let text = colours();
    for broken in [
        String::new(),
        "R0".to_owned(),
        text.replace("AD0", "BD0"),
        text.replace("AD0", "AD1"),
        text.replacen('2', "", 1),
        text.replace("',u)", "',s)"),
        format!("{text}x"),
        text.trim_end_matches("R0").to_owned(),
        format!("{text}D0"),
        format!("{}D0", text.trim_end_matches("R0")),
        format!("99999999999{}", text.trim_start_matches('2')),
        text.replace("('On'", "('On"),
        text.replace("R0", "R0('x','2',u,u)"),
        text.replace("(RGB(191, 64, 64))", "(HSL(1, 2, 3))"),
        text.replace("'Theme(RGB(191, 64, 64))'", "'HSL(1,2,3)'"),
        text.replace("'Theme(RGB(191, 64, 64))'", "'RGB(256,2,3)'"),
        text.replace("('Off'", "('O'ff'"),
    ] {
        assert!(parse(&broken).is_none(), "{broken:?}");
    }
}

#[test]
fn an_item_the_text_cannot_hold_has_no_text() {
    let mut item = Item::new(ItemType::ColorByValue, "{Status}");
    item.number = 1;
    item.assignments = vec![unique("On", ON)];
    assert!(write(&item, TEXT_FIELD).is_some());
    let mut changed = item.clone();
    changed.assignments[0].matches = Matches::Value("O'Brien".to_owned());
    assert_eq!(write(&changed, TEXT_FIELD), None, "a quote in a value has no read form");
    changed = item.clone();
    changed.tag = "note".to_owned();
    assert_eq!(write(&changed, TEXT_FIELD), None);
    changed = item.clone();
    changed.assignments.clear();
    assert_eq!(write(&changed, TEXT_FIELD), None);
    changed = item.clone();
    changed.coloring = ColoringMethod::Range;
    changed.assignments = vec![range("x", "5", "")];
    assert_eq!(write(&changed, NUMBER_FIELD), None, "a bound that is no number");
    changed.assignments = vec![range("0", "5", "")];
    changed.other_assignments = vec![unique("it's", ON)];
    assert_eq!(write(&changed, NUMBER_FIELD), None, "a quote in a value of the other table");
}
