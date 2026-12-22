use super::*;

/// A clipboard that refuses the formats named and holds what it was given. A refusal comes before anything changes, as the Windows setters make
/// their memory block or their metafile handle first.
#[derive(Default)]
struct Fake {
    held: Vec<Format>,
    refuses: Vec<Format>,
}

impl Board for Fake {
    fn put(&mut self, format: &Format, _bytes: &[u8], empty: bool) -> Result<(), ClipboardError> {
        if self.refuses.contains(format) {
            return Err(ClipboardError::Failed("refused".to_owned()));
        }
        if empty {
            self.held.clear();
        }
        self.held.push(format.clone());
        Ok(())
    }
}

fn made(formats: &[Format]) -> Vec<(Format, Arc<[u8]>)> {
    formats.iter().map(|format| (format.clone(), Arc::from(&b"data"[..]))).collect()
}

/// A clipboard that holds a bitmap from another program and refuses an EMF.
fn board() -> Fake {
    Fake { held: vec![Format::DibV5], refuses: vec![Format::Emf] }
}

#[test]
fn a_write_of_which_nothing_can_be_written_leaves_the_clipboard_as_it_was() {
    let mut board = board();
    let written = put_formats(&mut board, made(&[Format::Emf]), Vec::new());
    assert!(matches!(written, Err(ClipboardError::Failed(_))), "{written:?}");
    assert_eq!(board.held, [Format::DibV5], "the old data is still there");
}

#[test]
fn the_first_format_that_can_be_written_takes_the_old_datas_place() {
    let mut emf_first = board();
    let written = put_formats(&mut emf_first, made(&[Format::Emf, Format::Text]), Vec::new()).unwrap();
    assert_eq!(written.offered, [Format::Text]);
    assert!(matches!(written.left_out.as_slice(), [(Format::Emf, _)]), "{:?}", written.left_out);
    assert_eq!(emf_first.held, [Format::Text]);
    let mut emf_in_the_middle = board();
    let written = put_formats(&mut emf_in_the_middle, made(&[Format::Text, Format::Emf, Format::Png]), Vec::new()).unwrap();
    assert_eq!(written.offered, [Format::Text, Format::Png]);
    assert_eq!(emf_in_the_middle.held, [Format::Text, Format::Png]);
}

#[test]
fn a_block_of_no_bytes_is_not_put_and_does_not_take_the_old_datas_place() {
    let mut board = board();
    let empty: Vec<(Format, Arc<[u8]>)> = vec![(Format::Png, Arc::from(&b""[..]))];
    let written = put_formats(&mut board, empty, Vec::new());
    assert!(written.is_err(), "{written:?}");
    assert_eq!(board.held, [Format::DibV5]);
}
