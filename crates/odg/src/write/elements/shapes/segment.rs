//! points are placed). **A glued one is a connector** (a polyline has no glue another program keeps; [`super::Editor::connector_text`]).
//!
//! The element is a `draw:polyline` of `draw:points` (a `draw:path` of `svg:d` when a row is a curve) in a view box of the box of its outline, with the style of the segment as a `draw:line`
//! has it (its stroke, its dash, its line ends: [`super::Editor::line_text`] writes the same style), its layer, its name, its text and its alt text. **What the element cannot say is tier 2**:
//! the reader gives it back as a 2-D shape of its box, and DiaCraft's data carries the segment's frame (its ends, the pose they work out) and its geometry over that shape
//! ([`native::Frame::Segment`]), with the fingerprint of the outline written, so that a polyline another program edits is told and the markup then stands (`ext::tier3`).

use super::{Editor, Element, NewShape, NewWrote, TierCtx, WriteError, native, refuse, standard_connection};

impl Editor<'_, '_> {
    /// A new segment written as its outline: the element `placed` says, in the page's coordinates. See the module documentation.
        }
        let parent = self.parent_of(sheet)?;
        let kept_body = std::mem::take(&mut self.kept.body);
        let kept_before = std::mem::take(&mut self.kept.before);
        let alt = std::mem::take(&mut self.kept.alt);
        let asread = self.kept.read.take();
        geometry: false,
        outline_sections: 1,
        picture: false,
        // (The reader gives a polyline the four standard connection rows, as it gives every shape: a segment that holds none has them said gone.)
        connection: !sheet.sections.iter().any(|s| s.name.as_str() == "Connection") || standard_connection(sheet),
        connector: false,
        route: None,
        glued: [false, false],
        picture_bytes: None,
        expected: diacraft_doc::ShapeType::Shape,
        object: false,
    };
    // (It is glued at no end: the caller wrote a glued segment as a connector.)
