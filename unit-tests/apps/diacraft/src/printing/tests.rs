use super::*;

fn job() -> PrintJob {
    PrintJob {
        printer: Some("Office".to_owned()),
        title: "plan.vsdx".to_owned(),
        copies: 3,
        collate: true,
        duplex: Duplex::LongEdge,
        grayscale: true,
    }
}

#[test]
fn the_choices_become_the_spoolers_job_and_the_sheets_keep_their_size() {
    let spooler = spooler_job(&job());
    assert_eq!(spooler.printer.as_deref(), Some("Office"));
    assert_eq!((spooler.copies, spooler.collate, spooler.grayscale), (3, true, true));
    assert_eq!(spooler.duplex, Some(craft_print::Duplex::LongEdge));
    assert_eq!(spooler.scaling, craft_print::Scaling::Exact);
    assert_eq!(spooler.title, "plan.vsdx");
    assert!(spooler.grey_pages, "a black and white print is a PDF made grey, which a driver with no grey option still prints");
    assert_eq!(spooler.driver_settings, None, "no driver dialog is opened, so no driver's settings travel");
    let colour = spooler_job(&PrintJob { grayscale: false, ..job() });
    assert!(!colour.grey_pages && !colour.grayscale, "a colour print is neither");
    let default = spooler_job(&PrintJob { duplex: Duplex::PrinterDefault, ..job() });
    assert_eq!(default.duplex, None, "the printer's own setting stands");
    assert_eq!(spooler_job(&PrintJob { duplex: Duplex::OneSided, ..job() }).duplex, Some(craft_print::Duplex::Off));
    assert_eq!(spooler_job(&PrintJob { duplex: Duplex::ShortEdge, ..job() }).duplex, Some(craft_print::Duplex::ShortEdge));
}

/// Where a real printer would be reached, said without reaching it: `command_preview` describes the job and starts nothing.
#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn a_job_is_the_lp_command_for_the_printer_with_the_options_chosen() {
    let words = craft_print::command_preview(&spooler_job(&job())).expect("a spooler on this system");
    assert_eq!(
        words,
        [
            "lp",
            "-d",
            "Office",
            "-n",
            "3",
            "-t",
            "plan.vsdx",
            "-o",
            "collate=true",
            "-o",
            "sides=two-sided-long-edge",
            "-o",
            "print-color-mode=monochrome",
            "-o",
        ]
    );
}

/// A job cancelled before it starts is refused by the spooler's token and **nothing is started**: no `lp`, no file.
#[cfg(unix)]
#[test]
fn a_job_cancelled_before_it_is_sent_starts_no_process() {
    let cancel = PrintCancel::new();
    cancel.cancel();
    let error = SystemPrint.submit(b"%PDF-1.7", &job(), &cancel).unwrap_err();
    assert!(error.contains("cancelled before anything was sent"), "{error}");
}
