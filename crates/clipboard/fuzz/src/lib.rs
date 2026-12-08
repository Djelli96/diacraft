//! The law of the `x11_selection` target, which the crate's tests include: the X11 selection protocol against whatever a server and the other programs on it
//! could send, read from the input's bytes. The first byte chooses the largest piece the server takes; then bytes choose what the program does (copy, paste,
//! list, serve, close) and every answer and event the server gives, until they run out.

use std::time::{Duration, Instant};

use diacraft_clipboard::text::{from_system, to_windows};
use diacraft_clipboard::webmap;
use diacraft_clipboard::x11::port::{Atom, Event, Property, Request, Time, Window, XPort};
use diacraft_clipboard::x11::{Timing, X11Clipboard};
use diacraft_clipboard::{Backend, ClipboardError, CustomFormat, Format, Item, MAX_LISTED_FORMATS, Waker};

const OURS: Window = 10;
/// The most operations of one input.
const OPERATIONS: usize = 24;
/// The most names the server keeps.
const NAMES: usize = 64;

/// A server that answers from the input.
struct Scripted {
    input: Vec<u8>,
    at: usize,
    chunk: usize,
    names: Vec<String>,
    /// What our client last asked another owner for: selection, target, property and time, so that a right answer is often given.
    asked: Option<(Atom, Atom, Atom, Time)>,
    /// The property our client last touched, so that the server's time is often told.
    touched: Option<Atom>,
}

impl Scripted {
    fn byte(&mut self) -> Option<u8> {
        let b = self.input.get(self.at).copied()?;
        self.at += 1;
        Some(b)
    }

    fn pick(&mut self, from: &[u32]) -> u32 {
        let n = usize::from(self.byte().unwrap_or(0));
        from.get(n % from.len().max(1)).copied().unwrap_or(0)
    }

    fn some_atom(&mut self) -> Atom {
        let n = usize::from(self.byte().unwrap_or(0));
        // 0 is `None`; the rest are names the client interned, and one it did not.
        let count = self.names.len() + 2;
        match n % count {
            0 => 0,
            k => u32::try_from(k).unwrap_or(0) + 99,
        }
    }

    fn some_window(&mut self) -> Window {
        self.pick(&[0, OURS, 20, 30, 40, 41, 42, 43])
    }

    fn word(&mut self) -> u32 {
        let mut bytes = [0; 4];
        for b in &mut bytes {
            *b = self.byte().unwrap_or(0);
        }
        u32::from_le_bytes(bytes)
    }

    /// Now and then a request fails: as one about a window that is gone does, or the server is gone, or does not answer in time.
    fn may_fail(&mut self) -> Result<(), ClipboardError> {
        match self.byte() {
            Some(b) if b % 16 == 15 => Err(ClipboardError::Failed("BadWindow".to_owned())),
            Some(254) => Err(ClipboardError::Unavailable("lost".to_owned())),
            Some(253) => Err(ClipboardError::Timeout),
            _ => Ok(()),
        }
    }
}

impl XPort for Scripted {
    fn limit(&mut self, _deadline: Instant) {}

    fn atom(&mut self, name: &str) -> Result<Atom, ClipboardError> {
        let at = match self.names.iter().position(|n| n == name) {
            Some(at) => at,
            None if self.names.len() < NAMES => {
                self.names.push(name.to_owned());
                self.names.len() - 1
            }
            None => return Err(ClipboardError::Failed("too many atoms".to_owned())),
        };
        Ok(u32::try_from(at).unwrap_or(0) + 100)
    }

    fn atom_name(&mut self, atom: Atom) -> Result<String, ClipboardError> {
        self.names.get((atom as usize).wrapping_sub(100)).cloned().ok_or_else(|| ClipboardError::Failed("BadAtom".to_owned()))
    }

    fn window(&self) -> Window {
        OURS
    }

    fn set_owner(&mut self, _selection: Atom, _owner: Window, _time: Time) -> Result<(), ClipboardError> {
        self.may_fail()
    }

    fn owner(&mut self, _selection: Atom) -> Result<Window, ClipboardError> {
        Ok(self.pick(&[OURS, 0, 20, OURS]))
    }

    fn replace_bytes(&mut self, _window: Window, _property: Atom, _kind: Atom, data: &[u8]) -> Result<(), ClipboardError> {
        assert!(data.len() <= self.chunk, "a piece of {} bytes for a server that takes {}", data.len(), self.chunk);
        self.may_fail()
    }

    fn replace_words(&mut self, _window: Window, _property: Atom, _kind: Atom, _data: &[u32]) -> Result<(), ClipboardError> {
        self.may_fail()
    }

    fn touch_property(&mut self, _window: Window, property: Atom, _kind: Atom) -> Result<(), ClipboardError> {
        self.touched = Some(property);
        self.may_fail()
    }

    fn get_property(
        &mut self,
        _window: Window,
        _property: Atom,
        _delete: bool,
        _offset: u32,
        words: u32,
    ) -> Result<Option<Property>, ClipboardError> {
        let Some(shape) = self.byte() else { return Ok(None) };
        if shape % 11 == 10 {
            return Ok(None);
        }
        let kind = match shape % 5 {
            0 => self.atom("INCR")?,
            1 => self.atom("UTF8_STRING")?,
            2 => self.atom("ATOM")?,
            _ => self.some_atom(),
        };
        let bytes_after = match self.byte().unwrap_or(0) % 4 {
            0 => 0,
            1 => usize::from(self.byte().unwrap_or(0)),
            2 => usize::from(self.byte().unwrap_or(0)) * 1_000,
            _ => self.word() as usize,
        };
        // An owner that lies puts more in than was asked for.
        let most = usize::try_from(words).unwrap_or(usize::MAX).saturating_mul(4).saturating_add(8);
        let length = usize::from(self.byte().unwrap_or(0)).min(most);
        let value: Vec<u8> = (0..length).map_while(|_| self.byte()).collect();
        let format = *[8, 16, 32].get(usize::from(shape) % 3).unwrap_or(&8);
        Ok(Some(Property { kind, format, bytes_after, value }))
    }

    fn delete_property(&mut self, _window: Window, _property: Atom) -> Result<(), ClipboardError> {
        self.may_fail()
    }

    fn convert(&mut self, selection: Atom, target: Atom, property: Atom, time: Time) -> Result<(), ClipboardError> {
        self.asked = Some((selection, target, property, time));
        self.may_fail()
    }

    fn notify(&mut self, _request: &Request, _property: Atom) -> Result<(), ClipboardError> {
        self.may_fail()
    }

    fn watch(&mut self, _window: Window, _on: bool) -> Result<(), ClipboardError> {
        self.may_fail()
    }

    fn next_event(&mut self, _until: Instant) -> Result<Option<Event>, ClipboardError> {
        let Some(kind) = self.byte() else { return Ok(None) };
        Ok(Some(match kind % 9 {
            0 => Event::SelectionRequest(Request {
                requestor: self.some_window(),
                selection: if kind & 16 == 0 { self.atom("CLIPBOARD")? } else { self.some_atom() },
                target: self.some_atom(),
                property: self.some_atom(),
                time: if kind & 32 == 0 { 0 } else { self.word() },
            }),
            1 => Event::SelectionClear { selection: self.some_atom(), time: self.word() },
            2 => match self.asked {
                Some((selection, target, property, time)) if kind & 16 == 0 => {
                    let property = if kind & 32 == 0 { property } else { 0 };
                    Event::SelectionNotify { requestor: OURS, selection, target, property, time }
                }
                _ => Event::SelectionNotify {
                    requestor: self.some_window(),
                    selection: self.some_atom(),
                    target: self.some_atom(),
                    property: self.some_atom(),
                    time: self.word(),
                },
            },
            3 => Event::PropertyNotify { window: self.some_window(), property: self.some_atom(), time: self.word(), deleted: kind & 16 == 0 },
            4 => Event::DestroyNotify { window: self.some_window() },
            5 => Event::Woken,
            6 => return Ok(None),
            7 => Event::PropertyNotify { window: OURS, property: self.touched.unwrap_or(0), time: self.word(), deleted: false },
            _ => {
                let property = self.asked.map_or(0, |a| a.2);
                Event::PropertyNotify { window: OURS, property, time: self.word(), deleted: false }
            }
        }))
    }

    fn max_chunk(&self) -> usize {
        self.chunk
    }

    fn flush(&mut self) -> Result<(), ClipboardError> {
        Ok(())
    }

    fn waker(&self) -> Option<Waker> {
        None
    }
}

fn custom() -> Format {
    match CustomFormat::new("Mine", "app.mine", "application/x-mine") {
        Ok(custom) => Format::Custom(custom),
        Err(why) => panic!("the name is valid: {why}"),
    }
}

fn item(seed: u8) -> Item {
    let mut item = Item::new();
    let long = vec![seed; usize::from(seed) * 3];
    assert!(item.promise(custom(), move |_| Ok(long)).is_ok());
    assert!(item.promise(Format::Png, |_| Err("no picture".to_owned())).is_ok());
    assert!(item.add(Format::Text, "Alpha ✓".repeat(usize::from(seed % 8)).into_bytes()).is_ok());
    item
}

/// `text` as the program gets it back from the Windows form: NULs dropped, with LF between lines, but a NUL between CR and LF still leaves two breaks.
fn text_back(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push('\n');
            }
            '\n' => out.push('\n'),
            '\0' => {}
            c => out.push(c),
        }
    }
    out
}

/// Text in the systems' forms: lines kept, no NUL and no lone CR left, whatever came; a NUL between CR and LF keeps the two breaks apart.
fn text_law(bytes: &[u8]) {
    let text = String::from_utf8_lossy(bytes);
    let windows = to_windows(&text);
    assert!(!windows.contains('\0'));
    assert!(windows.split("\r\n").all(|line| !line.contains(['\r', '\n'])), "{windows:?}");
    let back = from_system(&windows);
    assert!(!back.contains(['\r', '\0']));
    assert_eq!(back, text_back(&text));
    assert!(!from_system(&text).contains(['\r', '\0']));
}

/// Runs the input against the law.
pub fn x11_selection(input: &[u8]) {
    let Some((chunk, rest)) = input.split_first() else { return };
    text_law(rest);
    let port = Scripted { input: rest.to_vec(), at: 0, chunk: usize::from(*chunk % 64) + 1, names: Vec::new(), asked: None, touched: None };
    let timing = Timing { transfer_idle: Duration::from_secs(1), chunk_idle: Duration::from_secs(1) };
    let Ok(mut clipboard) = X11Clipboard::with_timing(port, timing) else { return };
    for _ in 0..OPERATIONS {
        let Some(operation) = clipboard.port().byte() else { return };
        let deadline = Instant::now() + Duration::from_millis(100);
        let argument = clipboard.port().byte().unwrap_or(0);
        match operation % 6 {
            0 => {
                // Whatever the server does, a failed copy is an error and nothing more.
                let _ = clipboard.write(item(argument), deadline);
            }
            1 => {
                let format = match argument % 3 {
                    0 => Format::Text,
                    1 => Format::Png,
                    _ => custom(),
                };
                let cap = usize::from(argument) * 7;
                if let Ok(Some(data)) = clipboard.read(&format, cap, deadline) {
                    assert!(data.len() <= cap, "{} bytes for a cap of {cap}", data.len());
                }
            }
            2 => {
                if let Ok(names) = clipboard.formats(deadline) {
                    assert!(names.len() <= MAX_LISTED_FORMATS);
                }
            }
            3 => {
                let _ = clipboard.owns(deadline);
            }
            4 => {
                let _ = clipboard.serve(deadline);
            }
            _ => {
                let _ = clipboard.close(deadline);
            }
        }
    }
}

/// The law of the `web_format_map` target: any bytes as a browser's web custom format map. The first byte picks the MIME type asked for. A map past its cap
/// finds nothing; a number found is one of the numbered formats; and the map that gives the type that number, written for each system, finds it again.
pub fn web_format_map(data: &[u8]) {
    let Some((first, map)) = data.split_first() else { return };
    let mime = ["application/x-diacraft-shapes", "text/x-other", "", "a/b\u{e9}"][usize::from(*first) % 4];
    let found = webmap::find(map, mime);
    if map.len() > webmap::MAX_MAP_BYTES {
        assert_eq!(found, None);
    }
    if let Some(n) = found {
        assert!(n < webmap::MAX_FORMATS);
        assert!(webmap::data_format(n).is_some());
        for platform in [webmap::Platform::Windows, webmap::Platform::Mac, webmap::Platform::Unix] {
            assert_eq!(webmap::find(&webmap::write(mime, n, platform), mime), Some(n));
        }
    }
}
