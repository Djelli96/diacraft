//! What a file carries, in plain words (the native-format design's 5.6: "class names are plain words").
//!
//! A save across the formats routes what the target cannot say into its carrier, and **names each kind of it** in the `carried` field of the save result, so that nothing is carried (or left out)
//! without a word. The classes are found **in the model, by one counted walk**:
//!
//! * **Into a VSDX file** ([`into_vsdx`]): everything ODF-tagged (the `odf` side of every slot, the held values, the definitions, the layer set, the settings, the metadata, the style
//!   names), what a newer DiaCraft wrote that this build does not know (the `native` side), the parts and custom properties of the other formats. The walk **destructures each type of ODF data
//!   without `..`**, so a field the model gains is a compile error until it is classed, and a slot that holds anything but defaults is named by a class even when no finer word fits
//!   ("shape data", "page data", "style data", "document data").
//! * **Into an `.odg`**: the `.odg` writer says what it carried (`SaveNote::Carried`), in its own words ("shape data", "page data", "style data", "document data", "package parts", "macro
//!   project", "embedded objects"), which [`plain`] turns into the vocabulary; the window settings of the drawing are added here ([`into_odf`]).
//!
//! The words are the design's list ("line ends", "gradients", "hatches", "glue directions", "layer settings", "style names", "document properties", "settings", "macro project", "embedded
//! objects", "window settings", "unknown parts") and, for what it does not list, plain words of the same kind.

use std::collections::HashSet;

use diacraft_doc::{
    Cell, DefFamily, Document, Ext, Format, HeldGroup, Kept, OdfDoc, OdfPage, OdfRow, OdfShape, OdfStyle, OdfText, PartRole, RawAttrs, Row, Shape,
    ShapeList, Sheet, TextPart,
};

use super::hold::{is_macro_part, is_object_part};
use super::{MAX_STEPS, TOO_BIG};

/// The words, in the order a note lists them.
pub const VOCABULARY: [&str; 21] = [
    "line ends",
    "gradients",
    "hatches",
    "glue directions",
    "layer settings",
    "style names",
    "document properties",
    "settings",
    "macro project",
    "embedded objects",
    "window settings",
    "unknown parts",
    "dash patterns",
    "fill images",
    "page layouts",
    "package details",
    "digital signatures",
    "shape data",
    "page data",
    "style data",
    "document data",
];

const LINE_ENDS: usize = 0;
const GRADIENTS: usize = 1;
const HATCHES: usize = 2;
const GLUE_DIRECTIONS: usize = 3;
const LAYER_SETTINGS: usize = 4;
const STYLE_NAMES: usize = 5;
const DOCUMENT_PROPERTIES: usize = 6;
const SETTINGS: usize = 7;
const MACRO_PROJECT: usize = 8;
const EMBEDDED_OBJECTS: usize = 9;
const WINDOW_SETTINGS: usize = 10;
const UNKNOWN_PARTS: usize = 11;
const DASH_PATTERNS: usize = 12;
const FILL_IMAGES: usize = 13;
const PAGE_LAYOUTS: usize = 14;
const PACKAGE_DETAILS: usize = 15;
const DIGITAL_SIGNATURES: usize = 16;
const SHAPE_DATA: usize = 17;
const PAGE_DATA: usize = 18;
const STYLE_DATA: usize = 19;
const DOCUMENT_DATA: usize = 20;

/// A set of classes: a bit for each word of the [`VOCABULARY`].
        self.add(DOCUMENT_DATA);
    }

    pub(crate) fn add(&mut self, class: usize) {
        self.0 |= Classes::bit(class);
    }

    /// Whether the class is in.
    pub(crate) fn has(self, class: usize) -> bool {
        self.0 & Classes::bit(class) != 0
    }

    /// The bit of a class, and none for a class past the bits of the set (a class past `u32::MAX` was taken for the bit 31).
pub(crate) fn plain(writer_class: &str) -> Option<usize> {
    Some(match writer_class {
        "package parts" => UNKNOWN_PARTS,
        other => VOCABULARY.iter().position(|word| *word == other)?,
/// What the walk of the model counts: the steps taken, held to [`MAX_STEPS`] before the work is done.
struct Walk {
    classes: Classes,
    steps: u64,
    /// The sheets already looked at, by address: a sheet that many shapes share is looked at once.
    sheets: HashSet<usize>,
}

impl Walk {
    fn step(&mut self, n: usize) -> Result<(), &'static str> {
    fn kept(&mut self, kept: &Kept, class: usize) {
    fn slot_kept(&mut self, slot: &Ext<Kept>, class: usize) {
            self.kept(native, UNKNOWN_PARTS);
                Some("hatch") => HATCHES,
                Some("bitmap") => FILL_IMAGES,
                _ => GRADIENTS,
            },
            HeldGroup::Line => DASH_PATTERNS,
            HeldGroup::LineEnds => LINE_ENDS,
            HeldGroup::Glue => GLUE_DIRECTIONS,
            HeldGroup::Shadow | HeldGroup::Text | HeldGroup::Frame | HeldGroup::Geometry => SHAPE_DATA,
        };
        self.classes.add(class);
    }

    fn row(&mut self, row: &Row, other: usize) {
                self.classes.add(STYLE_NAMES);
            }
            if let Some(h) = held {
                self.held(h.group, &h.attrs);
            }
            self.kept(native, UNKNOWN_PARTS);
        }
    }

    fn cell(&mut self, cell: &Cell, other: usize) {
    fn sheet(&mut self, sheet: &Sheet, other: usize) -> Result<(), &'static str> {
                self.classes.add(SHAPE_DATA);
            }
            if matches!(part, TextPart::NativeRaw(_)) {
                self.classes.add(UNKNOWN_PARTS);
            self.kept(kept, SHAPE_DATA);
            if !paragraphs.is_empty() {
                self.classes.add(STYLE_NAMES);
            }
            self.kept(native, UNKNOWN_PARTS);
            self.kept(kept, SHAPE_DATA);
            if style_name.is_some() {
                self.classes.add(STYLE_NAMES);
                self.classes.add(SHAPE_DATA);
            }
            self.kept(native, UNKNOWN_PARTS);
        }
        if let Some(foreign) = &shape.foreign {
            self.slot_kept(&foreign.ext, SHAPE_DATA);
        }
        if let Some(text) = &shape.text {
            self.text(text);
        }
        self.sheet(&shape.sheet, SHAPE_DATA)
    }

    fn shapes(&mut self, list: &ShapeList) -> Result<(), &'static str> {
        // A walk with a stack of its own: a chain of groups as deep as the model allows is no recursion.
        let mut stack: Vec<&ShapeList> = vec![list];
        while let Some(list) = stack.pop() {
            for shape in list.iter() {
                self.shape(shape)?;
                if !shape.children.is_empty() {
                    stack.push(&shape.children);
                }
            }
        }
        Ok(())
    }

    fn page(&mut self, page: &diacraft_doc::Page) -> Result<(), &'static str> {
                self.classes.add(PAGE_LAYOUTS);
            }
            self.kept(kept, PAGE_DATA);
            self.kept(native, UNKNOWN_PARTS);
        }
        for connect in page.connects.iter() {
            self.slot_kept(&connect.ext, PAGE_DATA);
        }
        self.sheet(&page.sheet, PAGE_DATA)?;
        self.shapes(&page.shapes)
    }

    fn style(&mut self, style: &diacraft_doc::Style) -> Result<(), &'static str> {
                self.classes.add(STYLE_NAMES);
            }
            self.kept(kept, STYLE_DATA);
            for h in held {
                self.held(h.group, &h.attrs);
            }
            self.kept(native, UNKNOWN_PARTS);
        }
        self.sheet(&style.sheet, STYLE_DATA)
    }
}

/// The classes of the data of the `.odg` format (and of a newer DiaCraft) that `doc` holds, which a VSDX file has no place for: found by one walk of the model, held to [`MAX_STEPS`].
/// `macros` and `objects` say a macro project or objects of the other format ride (the VSDX writer says; some objects are written as embeddings and ride nowhere): their words are in the classes
/// then. The parts that ride are named by their roles: "digital signatures" and "unknown parts".
pub(crate) fn into_vsdx(doc: &Document, macros: bool, objects: bool) -> Result<Classes, &'static str> {
    let mut walk = Walk { classes: Classes::default(), steps: 0, sheets: HashSet::new() };
    if macros {
        walk.classes.add(MACRO_PROJECT);
    }
    if objects {
        walk.classes.add(EMBEDDED_OBJECTS);
        walk.kept(kept, DOCUMENT_DATA);
        if mimetype.is_some() || !roots.is_empty() || !manifest_rows.is_empty() {
            walk.classes.add(PACKAGE_DETAILS);
        }
        if !meta.is_empty() {
            walk.classes.add(DOCUMENT_PROPERTIES);
        }
        if settings.is_some() {
            walk.classes.add(SETTINGS);
                DefFamily::Marker => LINE_ENDS,
                DefFamily::Gradient | DefFamily::Opacity => GRADIENTS,
                DefFamily::Hatch => HATCHES,
                DefFamily::StrokeDash => DASH_PATTERNS,
                DefFamily::FillImage => FILL_IMAGES,
            });
        }
        if !layers.is_empty() {
            walk.classes.add(LAYER_SETTINGS);
        }
        if !styles.is_empty() {
            walk.classes.add(STYLE_NAMES);
        }
        walk.kept(native, UNKNOWN_PARTS);
            PartRole::Signature => DIGITAL_SIGNATURES,
            _ => UNKNOWN_PARTS,
        walk.classes.add(DOCUMENT_PROPERTIES);
    }
    for face in doc.fonts.iter() {
        walk.slot_kept(&face.ext, DOCUMENT_DATA);
    }
    walk.sheet(&doc.sheet, DOCUMENT_DATA)?;
        walk.slot_kept(&master.ext, DOCUMENT_DATA);
        walk.sheet(&master.sheet, DOCUMENT_DATA)?;
        classes.add(WINDOW_SETTINGS);
    word == VOCABULARY[SHAPE_DATA]
mod tests {
    use super::*;

    /// A class past the bits of the set is put in as none and is never found (a class past `u32::MAX` was taken for the bit 31, which no word names, and found there).
        assert!(set.is_empty() && !set.has(31));
        set.add(31);
        assert!(set.has(31) && !set.has(usize::MAX));
        set.add(DOCUMENT_DATA);
        assert_eq!(set.words(), vec!["document data".to_owned()]);
    }
}
