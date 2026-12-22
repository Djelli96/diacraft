use super::*;

#[test]
fn a_message_names_the_file_once() {
    assert_eq!(named("the table has no data rows", "/a/b/c.csv"), "c.csv: the table has no data rows");
    assert_eq!(named("c.csv: file not found", "/a/b/c.csv"), "c.csv: file not found");
}
