//! One item in several formats: promised formats are made on request, once, within the caps.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use diacraft_clipboard::{ClipboardError, CustomFormat, Format, Item, ItemError, MAX_ITEM_BYTES, MAX_OFFER_BYTES, MAX_OFFERS};

use crate::fake::{count, counted, shapes};

fn soon() -> Instant {
    Instant::now() + Duration::from_secs(5)
}

fn custom(n: usize) -> Format {
    Format::Custom(CustomFormat::new(&format!("F{n}"), &format!("f.{n}"), &format!("application/x-f{n}")).unwrap())
}

#[test]
fn one_item_offers_its_own_format_a_picture_and_text_and_makes_only_what_is_asked_for() {
    let (own, picture) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let mut item = Item::new();
    item.promise(shapes(), counted(&own, b"shapes")).unwrap();
    item.promise(Format::Png, counted(&picture, b"picture")).unwrap();
    item.add(Format::Text, b"Alpha".to_vec()).unwrap();
    assert_eq!(item.formats(), [shapes(), Format::Png, Format::Text]);
    assert!(!item.is_empty());
    assert_eq!((count(&own), count(&picture)), (0, 0), "nothing is made by offering it");

    assert_eq!(item.fetch(&Format::Text, soon()).unwrap().as_deref(), Some(&b"Alpha"[..]));
    assert_eq!((count(&own), count(&picture)), (0, 0));
    assert_eq!(item.fetch(&shapes(), soon()).unwrap().as_deref(), Some(&b"shapes"[..]));
    assert_eq!((count(&own), count(&picture)), (1, 0), "only the format asked for");
    assert_eq!(item.fetch(&shapes(), soon()).unwrap().as_deref(), Some(&b"shapes"[..]));
    assert_eq!(count(&own), 1, "made once, and kept");
    assert_eq!(item.fetch(&custom(9), soon()), Ok(None), "a format it does not offer");
    assert_eq!(count(&picture), 0);
}

#[test]
fn a_promise_that_fails_or_panics_is_a_failure_kept_and_not_tried_again() {
    let tried = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&tried);
    let mut item = Item::new();
    item.promise(Format::Png, move |_| {
        seen.fetch_add(1, Ordering::SeqCst);
        Err("no picture".to_owned())
    })
    .unwrap();
    item.promise(shapes(), |_| panic!("the renderer broke")).unwrap();
    for _ in 0..2 {
        assert_eq!(item.fetch(&Format::Png, soon()), Err(ClipboardError::Render("no picture".to_owned())));
        assert!(matches!(item.fetch(&shapes(), soon()), Err(ClipboardError::Render(_))), "a panic is a failure, not a crash");
    }
    assert_eq!(tried.load(Ordering::SeqCst), 1);
}

#[test]
fn a_promise_is_not_started_once_the_time_is_up_and_is_still_there_afterwards() {
    let made = Arc::new(AtomicUsize::new(0));
    let mut item = Item::new();
    item.promise(Format::Png, counted(&made, b"p")).unwrap();
    let past = Instant::now() - Duration::from_millis(1);
    assert_eq!(item.fetch(&Format::Png, past), Err(ClipboardError::Timeout));
    assert_eq!(count(&made), 0);
    assert_eq!(item.fetch(&Format::Png, soon()).unwrap().as_deref(), Some(&b"p"[..]));
}

#[test]
fn a_promise_is_told_how_large_and_how_late_it_may_be_and_a_larger_result_is_refused() {
    let deadline = soon();
    let mut item = Item::new();
    item.promise(Format::Png, move |budget| {
        assert_eq!(budget.max_bytes, MAX_OFFER_BYTES);
        assert_eq!(budget.deadline, deadline);
        Ok(vec![0; budget.max_bytes + 1])
    })
    .unwrap();
    assert_eq!(item.fetch(&Format::Png, deadline), Err(ClipboardError::TooLarge { limit: MAX_OFFER_BYTES }));
}

#[test]
fn an_item_holds_at_most_its_bytes_whatever_makes_them() {
    let mut item = Item::new();
    assert_eq!(item.add(shapes(), vec![0; MAX_OFFER_BYTES + 1]), Err(ItemError::TooLarge { limit: MAX_OFFER_BYTES }));
    item.add(custom(1), vec![0; MAX_OFFER_BYTES]).unwrap();
    item.add(custom(2), vec![0; MAX_ITEM_BYTES - MAX_OFFER_BYTES - 1]).unwrap();
    assert_eq!(item.add(custom(3), vec![0; 2]), Err(ItemError::TooLarge { limit: 1 }), "the item as a whole is capped");
    // A promise is given what is left, and held to it.
    item.promise(custom(4), |budget| {
        assert_eq!(budget.max_bytes, 1);
        Ok(vec![0; 2])
    })
    .unwrap();
    assert_eq!(item.fetch(&custom(4), soon()), Err(ClipboardError::TooLarge { limit: 1 }));
}

#[test]
fn an_item_holds_a_format_once_and_at_most_sixteen_of_them() {
    let mut item = Item::new();
    for n in 0..MAX_OFFERS {
        item.add(custom(n), vec![1]).unwrap();
    }
    assert_eq!(item.add(custom(MAX_OFFERS), vec![1]), Err(ItemError::TooMany));
    assert_eq!(item.promise(custom(MAX_OFFERS), |_| Ok(vec![])), Err(ItemError::TooMany));
    assert_eq!(item.add(custom(0), vec![1]), Err(ItemError::Duplicate));
    assert_eq!(item.formats().len(), MAX_OFFERS);
}

#[test]
fn text_is_utf8_whether_it_is_given_or_made() {
    let mut item = Item::new();
    assert_eq!(item.add(Format::Text, vec![0xff]), Err(ItemError::NotText));
    item.promise(Format::Text, |_| Ok(vec![0xc3])).unwrap();
    assert_eq!(item.fetch(&Format::Text, soon()), Err(ClipboardError::NotText));
    let mut text = Item::text("Ünïcødé ✓").unwrap();
    assert_eq!(text.formats(), [Format::Text]);
    assert_eq!(text.fetch(&Format::Text, soon()).unwrap().as_deref(), Some("Ünïcødé ✓".as_bytes()));
    assert!(Item::new().is_empty());
}
