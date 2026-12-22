use super::*;

#[test]
fn a_name_without_a_type_gets_csv_and_another_type_is_refused() {
    assert_eq!(with_csv_type("report"), Ok("report.csv".to_owned()));
    assert_eq!(with_csv_type("report."), Ok("report.csv".to_owned()));
    assert_eq!(with_csv_type("a/b/Report.CSV"), Ok("a/b/Report.CSV".to_owned()));
    let refused = with_csv_type("report.txt").unwrap_err();
    assert!(refused.contains(".txt") && refused.contains(".csv"), "{refused}");
}

#[test]
fn the_file_name_of_a_path_is_its_last_part() {
    assert_eq!(file_part("/home/a/Asset report.csv"), "Asset report.csv");
    assert_eq!(file_part("  plain.csv "), "plain.csv");
    assert_eq!(file_part(""), "");
}

#[test]
fn the_step_says_what_it_holds() {
    let mut step = RunStep::new(&Choices::default(), "a.csv".to_owned());
    assert_eq!(step.state(), json!({"format": "table", "path": "a.csv", "separator": "comma", "pages": "this", "message": null}));
    step.csv = true;
    step.all_pages = true;
    step.separator = "tab";
    step.message = Some("words".to_owned());
    assert_eq!(step.state(), json!({"format": "csv", "path": "a.csv", "separator": "tab", "pages": "all", "message": "words"}));
    step.edited();
    assert!(step.message.is_none());
}
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
