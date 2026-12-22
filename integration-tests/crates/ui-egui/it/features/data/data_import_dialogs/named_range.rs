//! The worksheet page of the Data Selector tells a named range from a worksheet that has its name, so the import reads the one the
//! person chose. The files are written by the test, and all their values are invented.

use serde_json::json;

use super::{click_and_rest, data_sets, file, finish, next_to, selector, to_file_page, window, workbook_with_names};
use crate::support::TempDir;

/// The named range `Notes`, which is `Data!A1:B3`, beside the worksheet `Notes`.
const NOTES_NAME: &str = r#"<definedName name="Notes">Data!$A$1:$B$3</definedName>"#;

#[test]
fn a_named_range_with_the_name_of_a_worksheet_is_imported_as_the_named_range() {
    let mut w = window();
    let dir = TempDir::new("selector");
    let book = file(&dir, "book.xlsx", &workbook_with_names(NOTES_NAME));
    to_file_page(&mut w, "excel", &book);
    next_to(&mut w, "table");
    assert_eq!(selector(&w)["choices"], json!(["Data", "Notes", "Notes"]));
    click_and_rest(&mut w, "data.selector.choice.1");
    assert_eq!(selector(&w)["headings"], json!(["Note"]), "the worksheet");
    click_and_rest(&mut w, "data.selector.choice.2");
    assert_eq!(selector(&w)["headings"], json!(["ID", "Name"]), "{}", selector(&w));
    finish(&mut w);
    let source = data_sets(&mut w)[0]["source"].clone();
    assert_eq!((&source["selection"], &source["named_range"]), (&json!("Notes"), &json!(true)));
    assert_eq!(data_sets(&mut w)[0]["rows"], json!(2));
}
