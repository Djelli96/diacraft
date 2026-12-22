#[test]
fn every_page_that_names_a_master_page_is_charged_a_step() {
    let pages: Vec<Page> = (0..20)
        .map(|id| {
            let mut page = Page::new(id, "Page");
            page.ext.make_mut().odf.master_page = Some(Arc::from("Default"));
            page
        })
        .collect();
    let slots: Vec<&Page> = pages.iter().collect();
    let run = |work: &mut WriteWork| {
        let mut masters = El { name: "office:master-styles".to_owned(), attrs: Vec::new(), children: Vec::new() };
        let (mut left, mut out) = (MOST, Left::default());
    };
    let mut work = WriteWork::default();
    run(&mut work).unwrap_or_else(|e| panic!("{e}"));
    // A step for each page, and one for the one name.
    assert_eq!(work.steps_used(), 21);
    let refused = run(&mut WriteWork { step_cap: 5, ..WriteWork::default() }).unwrap_err().to_string();
    assert!(refused.contains("steps of looking namespace prefixes up and of comparing the drawing with the file"), "{refused}");
}
