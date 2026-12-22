//! Saving across the VSDX and OpenDocument formats (the native-format design's sections 5.1, 5.6 and 6; harvested from the shelved the `across/`).
//!
//! A drawing read from a VSDX file is saved as an `.odg` or an `.otg`, and a drawing read from an `.odg` as one of the six VSDX types, **by the model writer of the target**: it writes the
//! file from the model alone, and what the target cannot say rides in its carrier (VSDX's solution part and `/diacraft/` parts, the `.odg`'s DiaCraft document file and folder). **Nothing is
//! stripped**: the `strip.rs` emptied every `raw` and `passthrough` on the way across, and the model now holds each format's data tagged and routed instead (the design's 3.2).
//!
//! * [`hold`]: **what the drawing holds** of the two things a person may choose to leave out, **macro projects** and **embedded objects**, and the model without them ([`hold::without_objects`]).
//!   They are **options, never requirements** (`drop_macros`, `drop_objects`: the design's Owner 9): a macro project of either language goes into a VSDX file only of a macro-enabled type
//!   (Call 17), and a save to a macro-free type without `drop_macros` is refused in words that name the macro-enabled types as the other way out.
//! * [`onto`]: the model a model writer is given for a drawing of the other format: the objects left out when asked, and the cells a VSDX writer needs to draw a picture an `.odg` held.
//! * [`fields`]: **the field rows of a VSDX file**: the `Type`, the `Format` and the unit a field row of an `.odg`, of an older build or of a program of another kind lacks, for the copy a VSDX writer is given.
//! * [`text_rows`]: **the text rows of a VSDX file**: the cells a `Character` or `Paragraph` row past the first of an `.odg` or of an older build lacks, for the copy a VSDX writer is given.
//! * [`natively`]: **the objects a VSDX file holds once, as embeddings**: a save into the file is given the drawing, and the baseline, without the parts the embeddings were written from.
//! * [`classes`]: **what the file carries**, in plain words: the classes of data a VSDX file has no place for ("line ends", "gradients", ...), found by one counted walk of the model.
//! * [`note`]: **the save note** (the design's 5.6): the structured `carried` field of the save result, never a warning (ODF decision 8), and its words, exactly.
//!
//! **The model after a save across to VSDX.** The file written is the drawing's own from then on (Save As switches the working file, Call 15), and the splice writer compares the drawing with the
//! file as it reads. A drawing read from an `.odg` holds an object frame where the file holds an embedding, so the next save into the file would refuse "a change to the picture of a shape":
//! the save **adopts the model the file reads as** (`Session::adopt_saved`) when that holds everything the drawing did, which the read's own report says (every item came back) and the options
//! left nothing out. Otherwise the drawing is kept as it is, and a later save into the file says in words what it cannot write. **Which drawings** ([`adopts_by_working_file`]): one read
//! from an `.odg`, and a `.diacraft` drawing or one with no working file (a new one, or one made from a template) when the writer was given pictures an `.odg` held; never a drawing that holds none, or one read
//! from a VSDX file.
pub mod note;
    let mut found = if rides { classes::into_vsdx(doc, writer.macros, writer.objects)? } else { classes::Classes::default() };
/// **A save across to a VSDX type refuses what a save of the drawing as an `.odg` refuses**, for a drawing that holds the data of an `.odg` (it was read from one, or from a `.diacraft`
/// file made of one): **the `.odg` model writer's own rule** (`diacraft_odg::model_refusal`), which that writer calls too, so the two cannot drift. An evidence run found the crossing (`.odg` to `.diacraft`
/// to VSDX to `.diacraft` to `.odg`) finishing in 65 trips that the plain visit refuses, and losing frames, pictures, tables, objects and paragraphs with no word. A VSDX drawing (one that holds no
/// `.odg`'s data) is no crossing of this kind and is not judged here: its pictures are the VSDX writer's to write. → the words of the refusal, with the way out.
mod tests {
    use super::*;
    use crate::file::FileFormat;
    /// file (made from a template), is when the writer was given pictures an `.odg` held (`boxed`). Over every working file and a drawing with none, some and many such pictures.
    /// A `.diacraft` drawing, or one with no working file, whose field rows were given the `Type`, the `Format` or the unit they lacked becomes the model its file reads as (the file holds
    /// A `.diacraft` drawing, or one with no working file, whose `User` and `Field` text was given the unit `STR` becomes the model its file reads as (the file holds the units and the
}
