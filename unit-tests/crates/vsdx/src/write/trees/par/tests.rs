use super::*;

fn parts() -> (Vec<u8>, Vec<u8>) {
    let ns = crate::ns::NS_2012;
    (format!("<PageContents xmlns=\"{ns}\"/>").into_bytes(), format!("<PageContents xmlns=\"{ns}\"><!-- two --></PageContents>").into_bytes())
}

fn job<'r>(root: &'static str, shapes: &'r ShapeList, connects: &'r Connects) -> Rewrite<'r> {
    Rewrite {
        part: "/visio/pages/page1.xml".to_owned(),
        root,
        shapes: (shapes, shapes),
        connects: (connects, connects),
        rels_made: false,
        anew: false,
    }
}

#[test]
fn a_worker_that_panics_is_an_error_of_the_save_in_words_and_the_parts_before_it_do_not_matter() {
    let (shapes, connects) = (ShapeList::default(), Connects::default());
    let ok = job("PageContents", &shapes, &connects);
    let bad = job("Panics", &shapes, &connects);
    let (empty, _) = parts();
    for threads in [2, 7, 31] {
        let work = [(&ok, empty.as_slice()), (&bad, empty.as_slice()), (&ok, empty.as_slice())];
        let error = patch_together(threads, &work).err();
        assert!(matches!(error, Some(WriteError::Worker(what)) if what.contains("patched a page")), "{threads} threads: {error:?}");
        let words = error.map(|e| e.to_string()).unwrap_or_default();
        assert!(words.contains("a worker thread of the save stopped"), "{words}");
    }
}

#[test]
fn parts_patched_together_come_back_in_the_order_they_were_given() {
    let (shapes, connects) = (ShapeList::default(), Connects::default());
    let ok = job("PageContents", &shapes, &connects);
    let (empty, noted) = parts();
    let (a, b) = (empty.as_slice(), noted.as_slice());
    let work = [(&ok, a), (&ok, b), (&ok, a), (&ok, b), (&ok, a)];
    let one = patch_together(1, &work).expect("patched");
    let many = patch_together(31, &work).expect("patched");
    assert_eq!(one, many);
    assert_eq!(one.len(), 5);
    assert_ne!(one.first(), one.get(1), "the two parts are not the same bytes");
}
