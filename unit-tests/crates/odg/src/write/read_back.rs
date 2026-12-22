    let texts = |paras: Vec<(usize, String)>| [(PartKind::Content, out_of(vec![(0, 1, paras)], Vec::new()))];
    let mut work = WriteWork::default();
    assert_eq!(work.checked_paragraphs, 1, "the paragraph was read back");
    assert!(
    let kids = |attrs: Vec<(Ns, &'static str)>| [(PartKind::Content, out_of(Vec::new(), vec![(0, 1, attrs)]))];
    let mut work = WriteWork::default();
    assert_eq!(work.page_steps, 1, "each page added is one step");
    assert!(
            .contains("a page that was added does not name the master page it was written to")
    );
    assert!(
            .contains("a page that was added is not in the part made")
    );
    let ghost = content.replace("M0", "Ghost");
    assert!(
            .contains("a master page a new page names is not there")
    );
    assert!(limit(refused.clone()).is_some_and(|(what, _)| what.contains("steps")), "the pages added are counted against the cap: {refused:?}");
}

