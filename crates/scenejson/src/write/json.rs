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
/// What a finished element has beside the fields of its record.
pub(super) struct Written {
struct Num(f64);
struct Point<'a>(&'a [f64; 2]);
/// A setting of an element: a number, a word or nothing.
struct Said<'a>(&'a Setting);
struct Round(f64, f64);
struct Bound<'a>(&'a (String, &'static str));
struct Held<'a>(&'a Binding, &'a str);
struct Cropped<'a>(&'a Crop);
struct Out<'a> {
    element: &'a Element,
    written: &'a Written,
    now: i64,
}
pub(super) struct Files {
    entries: Vec<File>,
struct File {
    id: String,
    mime: &'static str,
    url: String,
}
impl Files {
    pub(super) fn new(limits: &Limits) -> Files {
    pub(super) fn id(&self, at: usize) -> Option<String> {
    pub(super) fn add(&mut self, picture: &Picture<'_>) -> Result<Option<usize>, WriteError> {
struct Pictures<'a>(&'a Scene);
struct Elements<'a>(&'a Scene);
struct FileOf<'a>(&'a Scene, Rgba);
struct ClipboardOf<'a>(&'a Scene);
struct Bounded {
    text: Vec<u8>,
    most: usize,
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
