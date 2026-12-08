//! A paste from a pipe, as Wayland gives data: capped and timed whatever the owner writes.

use std::io::{Read, Write};
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use diacraft_clipboard::ClipboardError;
use diacraft_clipboard::pipe::read_capped;

/// A pipe that counts the bytes it gives the reader.
struct Counted {
    pipe: UnixStream,
    bytes: Arc<AtomicUsize>,
}

impl Read for Counted {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.pipe.read(buf)?;
        self.bytes.fetch_add(n, Ordering::SeqCst);
        Ok(n)
    }
}

impl AsFd for Counted {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.pipe.as_fd()
    }
}

fn soon() -> Instant {
    Instant::now() + Duration::from_secs(10)
}

fn short() -> Instant {
    Instant::now() + Duration::from_millis(150)
}

fn pipe() -> (UnixStream, UnixStream) {
    UnixStream::pair().unwrap()
}

#[test]
fn a_whole_answer_is_read_to_its_end_up_to_the_cap() {
    let (reader, mut writer) = pipe();
    let sent: Vec<u8> = (0..200_000u32).map(|n| n.to_le_bytes()[0]).collect();
    let expected = sent.clone();
    let owner = std::thread::spawn(move || writer.write_all(&sent));
    assert_eq!(read_capped(reader, expected.len(), soon()), Ok(expected));
    owner.join().unwrap().unwrap();
}

#[test]
fn more_than_the_cap_is_refused_though_the_owner_writes_without_end() {
    let (reader, mut writer) = pipe();
    let read = Arc::new(AtomicUsize::new(0));
    let counted = Counted { pipe: reader, bytes: Arc::clone(&read) };
    let owner = std::thread::spawn(move || while writer.write_all(&[7; 4096]).is_ok() {});
    assert_eq!(read_capped(counted, 100_000, soon()), Err(ClipboardError::TooLarge { limit: 100_000 }));
    owner.join().unwrap();
    let got = read.load(Ordering::SeqCst);
    assert!(got <= 100_000 + 64 * 1024, "{got} bytes read for a cap of 100,000: it kept reading past the cap");
}

#[test]
fn an_owner_that_writes_nothing_or_a_byte_at_a_time_is_a_timeout() {
    let (reader, writer) = pipe();
    let read = Arc::new(AtomicUsize::new(0));
    let counted = Counted { pipe: reader, bytes: Arc::clone(&read) };
    assert_eq!(read_capped(counted, 100, short()), Err(ClipboardError::Timeout));
    assert_eq!(read.load(Ordering::SeqCst), 0, "nothing was written to read");
    drop(writer);
    let (reader, mut writer) = pipe();
    let read = Arc::new(AtomicUsize::new(0));
    let counted = Counted { pipe: reader, bytes: Arc::clone(&read) };
    let owner = std::thread::spawn(move || {
        while writer.write_all(&[1]).is_ok() {
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    assert_eq!(read_capped(counted, usize::MAX, short()), Err(ClipboardError::Timeout));
    let got = read.load(Ordering::SeqCst);
    owner.join().unwrap();
    assert!(got < 10_000, "{got} bytes read before the deadline: it kept reading past it");
}

#[test]
fn an_empty_answer_is_empty() {
    let (reader, writer) = pipe();
    drop(writer);
    assert_eq!(read_capped(reader, 0, soon()), Ok(Vec::new()));
}
