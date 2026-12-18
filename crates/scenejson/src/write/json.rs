//! The JSON of a written scene: its envelope, its elements and its pictures.
use std::collections::HashMap;
use std::io;

use diacraft_color::Rgba;
use diacraft_doc::splitmix64;
use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};

use super::{Crop, Picture, Scene, WriteError, grouped, place};
use crate::Limits;
use crate::scene::{Binding, Element};
use crate::setting::Setting;

/// The `source` every file names, from every build.
pub const SOURCE: &str = "https://diacraft.dev";

/// What a finished element has beside the fields of its record.
pub(super) struct Written {
    pub id: String,
    pub seed: u64,
    pub nonce: u64,
    pub index: String,
    pub groups: Vec<String>,
    pub bound: Vec<(String, &'static str)>,
    pub container: Option<String>,
    pub ends: [Option<String>; 2],
    pub autosize: bool,
    pub closed: bool,
    pub crop: Option<Crop>,
}

/// A number as a script writes it: a whole one with no point.
struct Num(f64);
impl Serialize for Num {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        const WHOLE: f64 = 9e15;
        if self.0.fract() == 0. && self.0.abs() < WHOLE { s.serialize_i64(self.0 as i64) } else { s.serialize_f64(self.0) }
    }
}
struct Point<'a>(&'a [f64; 2]);
impl Serialize for Point<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(self.0.iter().map(|n| Num(*n)))
    }
}
/// A setting of an element: a number, a word or nothing.
struct Said<'a>(&'a Setting);
impl Serialize for Said<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Setting::Number(n) => Num(*n).serialize(s),
            Setting::Text(word) => s.serialize_str(word),
            _ => s.serialize_none(),
        }
    }
}
struct Round(f64, f64);
impl Serialize for Round {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(2))?;
        map.serialize_entry("type", &Num(self.0))?;
        map.serialize_entry("value", &Num(self.1))?;
        map.end()
    }
}
struct Bound<'a>(&'a (String, &'static str));
impl Serialize for Bound<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(2))?;
        map.serialize_entry("id", &self.0.0)?;
        map.serialize_entry("type", self.0.1)?;
        map.end()
    }
}
struct Held<'a>(&'a Binding, &'a str);
impl Serialize for Held<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let Held(binding, target) = self;
        let mut map = s.serialize_map(None)?;
        map.serialize_entry("elementId", target)?;
        map.serialize_entry("mode", &binding.mode)?;
        map.serialize_entry("fixedPoint", &binding.fixed_point.as_ref().map(Point))?;
        map.serialize_entry("focus", &binding.focus.map(Num))?;
        map.serialize_entry("gap", &binding.gap.map(Num))?;
        map.end()
    }
}
struct Cropped<'a>(&'a Crop);
impl Serialize for Cropped<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let Crop { x, y, width, height, natural } = *self.0;
        let mut map = s.serialize_map(None)?;
        for (name, n) in [("x", x), ("y", y), ("width", width), ("height", height), ("naturalWidth", natural.0), ("naturalHeight", natural.1)] {
            map.serialize_entry(name, &Num(place::px(n)))?;
        }
        map.end()
    }
}

struct Out<'a> {
    element: &'a Element,
    written: &'a Written,
    now: i64,
}
impl Serialize for Out<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let Out { element: e, written: w, now } = self;
        let mut map = s.serialize_map(None)?;
        map.serialize_entry("id", &w.id)?;
        map.serialize_entry("type", &e.kind)?;
        for (name, n) in [("x", e.x), ("y", e.y), ("width", e.width), ("height", e.height), ("angle", e.angle)] {
            map.serialize_entry(name, &Num(n))?;
        }
        for (name, setting) in [
            ("strokeColor", &e.stroke),
            ("backgroundColor", &e.background),
            ("fillStyle", &e.fill_style),
            ("strokeWidth", &e.stroke_width),
            ("strokeStyle", &e.stroke_style),
            ("roughness", &e.roughness),
            ("opacity", &e.opacity),
        ] {
            map.serialize_entry(name, &Said(setting))?;
        }
        map.serialize_entry("groupIds", &w.groups)?;
        map.serialize_entry("frameId", &e.frame)?;
        map.serialize_entry("index", &w.index)?;
        map.serialize_entry("roundness", &e.corner.kind.zip(e.corner.value).map(|(kind, value)| Round(kind, value)))?;
        map.serialize_entry("seed", &w.seed)?;
        map.serialize_entry("version", &1)?;
        map.serialize_entry("versionNonce", &w.nonce)?;
        map.serialize_entry("isDeleted", &false)?;
        map.serialize_entry("boundElements", &w.bound.iter().map(Bound).collect::<Vec<_>>())?;
        map.serialize_entry("updated", now)?;
        // The schema's "creation time unknown".
        map.serialize_entry("created", &None::<i64>)?;
        map.serialize_entry("link", &e.link)?;
        map.serialize_entry("locked", &e.locked)?;
        self.own_fields(&mut map)?;
        map.end()
    }
}
impl Out<'_> {
    /// The fields that only elements of this type have.
    fn own_fields<M: SerializeMap>(&self, map: &mut M) -> Result<(), M::Error> {
        let Out { element: e, written: w, .. } = self;
        match e.kind.as_str() {
            "text" => {
                map.serialize_entry("text", &e.text)?;
                map.serialize_entry("fontSize", &Said(&e.font_size))?;
                map.serialize_entry("fontFamily", &Said(&e.font_family))?;
                map.serialize_entry("textAlign", &Said(&e.text_align))?;
                map.serialize_entry("verticalAlign", &Said(&e.vertical_align))?;
                map.serialize_entry("containerId", &w.container)?;
                map.serialize_entry("originalText", &e.original_text)?;
                map.serialize_entry("autoResize", &w.autosize)?;
                map.serialize_entry("lineHeight", &Said(&e.line_height))?;
                if let Some(share) = e.label_position {
                    map.serialize_entry("labelPosition", &Num(place::px(share)))?;
                }
            }
            "line" | "arrow" => {
                map.serialize_entry("points", &e.points.iter().map(Point).collect::<Vec<_>>())?;
                let [start, end] = &w.ends;
                for (name, binding, target) in [("startBinding", &e.start_binding, start), ("endBinding", &e.end_binding, end)] {
                    map.serialize_entry(name, &binding.as_ref().zip(target.as_deref()).map(|(binding, target)| Held(binding, target)))?;
                }
                // Both are always written: the source editor draws an arrowhead for an end that an arrow does not name.
                map.serialize_entry("startArrowhead", &Said(&e.start_arrow))?;
                map.serialize_entry("endArrowhead", &Said(&e.end_arrow))?;
                if e.kind == "arrow" {
                    map.serialize_entry("elbowed", &false)?;
                } else {
                    map.serialize_entry("polygon", &w.closed)?;
                }
            }
            "image" => {
                map.serialize_entry("fileId", &e.file)?;
                map.serialize_entry("status", "saved")?;
                map.serialize_entry("scale", &e.scale.iter().map(|n| Num(*n)).collect::<Vec<_>>())?;
                map.serialize_entry("crop", &w.crop.as_ref().map(Cropped))?;
            }
            _ => {}
        }
        Ok(())
    }
}

/// The pictures of a scene, each distinct one once, within what the reader takes of one and of all of them.
pub(super) struct Files {
    entries: Vec<File>,
    by_bytes: HashMap<Vec<u8>, usize>,
    /// The most bytes of one picture, of all of them, and of their texts together.
    caps: [usize; 3],
    bytes: usize,
    texts: usize,
}
struct File {
    id: String,
    mime: &'static str,
    url: String,
}
impl Files {
    pub(super) fn new(limits: &Limits) -> Files {
        // The text of the pictures leaves room for the elements beside them.
        let text = limits.max_file_bytes.min(64 << 20) / 4 * 3;
        Files {
            entries: Vec::new(),
            by_bytes: HashMap::new(),
            caps: [limits.max_image_bytes.min(16 << 20), limits.max_media_bytes.min(64 << 20), text],
            bytes: 0,
            texts: 0,
        }
    }
    /// The `fileId` of the picture at `at`.
    pub(super) fn id(&self, at: usize) -> Option<String> {
        self.entries.get(at).map(|file| file.id.clone())
    }
    /// The place of the picture, which is now among the files; `None` for one that has no room there.
    pub(super) fn add(&mut self, picture: &Picture<'_>) -> Result<Option<usize>, WriteError> {
        if let Some(at) = self.by_bytes.get(picture.bytes) {
            return Ok(Some(*at));
        }
        let [one, all, texts] = self.caps;
        let size = picture.bytes.len();
        let text = size.div_ceil(3).saturating_mul(4).saturating_add(64);
        if size > one || self.bytes.saturating_add(size) > all || self.texts.saturating_add(text) > texts {
            return Ok(None);
        }
        let mut url = String::new();
        url.try_reserve(text).map_err(|_| WriteError::memory())?;
        url.push_str("data:");
        url.push_str(picture.mime);
        url.push_str(";base64,");
        base64::Engine::encode_string(&base64::engine::general_purpose::STANDARD, picture.bytes, &mut url);
        (self.bytes, self.texts) = (self.bytes + size, self.texts + text);
        let id = self.new_id(picture.bytes);
        let at = self.entries.len();
        self.by_bytes.insert(picture.bytes.to_vec(), at);
        self.entries.push(File { id, mime: picture.mime, url });
        Ok(Some(at))
    }
    /// 40 hexadecimal digits that only these bytes have in this file, and the same at every save.
    fn new_id(&self, bytes: &[u8]) -> String {
        let mut sum = bytes.chunks(8).fold(bytes.len() as u64, |sum, chunk| {
            splitmix64(chunk.iter().fold(sum.rotate_left(1), |n, byte| n.wrapping_shl(8) ^ n.wrapping_shr(56) ^ u64::from(*byte)))
        });
        loop {
            let mut id = String::with_capacity(48);
            for _ in 0..3 {
                sum = splitmix64(sum);
                id.push_str(&format!("{sum:016x}"));
            }
            id.truncate(40);
            if !self.entries.iter().any(|file| file.id == id) {
                return id;
            }
        }
    }
}
struct Pictures<'a>(&'a Scene);
impl Serialize for Pictures<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        struct One<'a>(&'a File, i64);
        impl Serialize for One<'_> {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                let mut map = s.serialize_map(Some(4))?;
                map.serialize_entry("mimeType", self.0.mime)?;
                map.serialize_entry("id", &self.0.id)?;
                map.serialize_entry("dataURL", &self.0.url)?;
                map.serialize_entry("created", &self.1)?;
                map.end()
            }
        }
        s.collect_map(self.0.files.entries.iter().map(|file| (&file.id, One(file, self.0.now))))
    }
}
struct Elements<'a>(&'a Scene);
impl Serialize for Elements<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut list = s.serialize_seq(Some(self.0.elements.len()))?;
        for (element, written) in &self.0.elements {
            list.serialize_element(&Out { element, written, now: self.0.now })?;
        }
        list.end()
    }
}

struct FileOf<'a>(&'a Scene, Rgba);
impl Serialize for FileOf<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        struct State(Rgba);
        impl Serialize for State {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                let Rgba { r, g, b, .. } = self.0;
                s.collect_map([("viewBackgroundColor", format!("#{r:02x}{g:02x}{b:02x}"))])
            }
        }
        let mut map = s.serialize_map(Some(6))?;
        map.serialize_entry("type", "excalidraw")?;
        map.serialize_entry("version", &2)?;
        map.serialize_entry("source", SOURCE)?;
        map.serialize_entry("elements", &Elements(self.0))?;
        map.serialize_entry("appState", &State(self.1))?;
        map.serialize_entry("files", &Pictures(self.0))?;
        map.end()
    }
}
struct ClipboardOf<'a>(&'a Scene);
impl Serialize for ClipboardOf<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(3))?;
        map.serialize_entry("type", "excalidraw/clipboard")?;
        map.serialize_entry("elements", &Elements(self.0))?;
        map.serialize_entry("files", &Pictures(self.0))?;
        map.end()
    }
}

/// Text that stops at a size: what the reader takes of a file.
struct Bounded {
    text: Vec<u8>,
    most: usize,
}
impl io::Write for Bounded {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.most.saturating_sub(self.text.len()) {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        self.text.try_reserve(bytes.len()).map_err(|_| io::ErrorKind::OutOfMemory)?;
        self.text.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
/// What stopped the writer. A bounded text gives two reasons, and the records of a scene none of their own.
fn stopped(error: &serde_json::Error, most: usize) -> WriteError {
    if error.io_error_kind() == Some(io::ErrorKind::OutOfMemory) {
        return WriteError::memory();
    }
    WriteError::large(format!("its text is longer than {} bytes", grouped(most)))
}

/// The text of a file of `scene`, keys in the source editor's order and two spaces to a level.
pub(super) fn file(scene: &Scene, paper: Rgba) -> Result<Vec<u8>, WriteError> {
    let mut out = Bounded { text: Vec::new(), most: scene.most };
    serde_json::to_writer_pretty(&mut out, &FileOf(scene, paper)).map_err(|error| stopped(&error, scene.most))?;
    Ok(out.text)
}
/// The clipboard text of `scene`, on one line.
pub(super) fn clipboard(scene: &Scene) -> Result<Vec<u8>, WriteError> {
    let mut out = Bounded { text: Vec::new(), most: scene.most };
    serde_json::to_writer(&mut out, &ClipboardOf(scene)).map_err(|error| stopped(&error, scene.most))?;
    Ok(out.text)
}
