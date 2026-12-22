use super::*;

#[test]
fn the_oldest_paths_survive_overflow_and_the_warning_keeps_its_place() {
    let opens = DocumentOpens::default();
    let root = std::env::current_dir().unwrap();
    for n in 0..MAX_PENDING + 100 {
        opens.push(&root.join(n.to_string()));
    }
    assert_eq!(opens.next(), Some(Request::Open(root.join("0"))));
    assert_eq!(opens.next(), Some(Request::Open(root.join("1"))));
    opens.push(&root.join("after"));
    for n in 2..MAX_PENDING {
        assert_eq!(opens.next(), Some(Request::Open(root.join(n.to_string()))));
    }
    assert_eq!(opens.next(), Some(Request::Full));
    assert_eq!(opens.next(), Some(Request::Open(root.join("after"))));
    assert_eq!(opens.next(), None);
}

#[test]
fn a_bad_path_is_reported_in_order_and_never_reinterpreted_as_a_local_name() {
    let opens = DocumentOpens::default();
    let root = std::env::current_dir().unwrap();
    for path in [PathBuf::new(), PathBuf::from("https://example.org/a.diacraft"), root.join("bad\0name"), root.join("x".repeat(MAX_PATH_BYTES))] {
        opens.push(&path);
        assert!(matches!(opens.next(), Some(Request::Refused(_))));
    }
    let path = root.join("Café + 100%20 #.diacraft");
    opens.push(&path);
    assert_eq!(opens.next(), Some(Request::Open(path)));
}

#[test]
fn an_event_wakes_the_attached_idle_window_and_decoder_errors_keep_their_place() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let opens = DocumentOpens::default();
    let ctx = Context::default();
    let _app = DiacraftApp::new(diacraft_engine::Session::new(), None).with_document_opens(opens.clone(), &ctx);
    for _ in 0..4 {
        let mut frame = ctx.run_ui(egui::RawInput::default(), |_| {});
        frame.textures_delta.clear();
    }
    let woke = Arc::new(AtomicBool::new(false));
    let called = Arc::clone(&woke);
    ctx.set_request_repaint_callback(move |_| called.store(true, Ordering::SeqCst));
    let path = std::env::current_dir().unwrap().join("warm.diacraft");
    opens.push(&path);
    opens.reject("not a local file URL");
    assert!(woke.load(Ordering::SeqCst), "a parked event loop must receive a repaint request");
    assert_eq!(opens.next(), Some(Request::Open(path)));
    assert!(matches!(opens.next(), Some(Request::Refused(reason)) if reason.contains("not a local file URL")));
}

#[cfg(unix)]
#[test]
fn non_utf8_file_names_reach_the_reader_byte_for_byte() {
    use std::os::unix::ffi::OsStrExt;
    let opens = DocumentOpens::default();
    let path = Path::new(std::ffi::OsStr::from_bytes(b"/test/A\xff.diacraft"));
    opens.push(path);
    assert_eq!(opens.next(), Some(Request::Open(path.to_owned())));
}
