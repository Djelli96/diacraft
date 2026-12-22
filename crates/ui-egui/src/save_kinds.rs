//! **Which is the engine's to say.** The window keeps no table of the saves across formats that are written: for each kind it might offer it asks
//! [`diacraft_engine::Session::save_as_allows`], the save-path table asked without saving, and offers what it allows (a saving of a `.diacraft` drawing as an `.odg` is
//! refused until that writer is wired, and then this list gains it with no change here). **The order is the window's**, the design's section 7:
//!
//! - the drawing's **own type first**, the one the dialog selects: what it was read as or last saved as, and for a new drawing, `.diacraft`;
//! - then for a stencil, `.diacraft-stencil` and the VSDX stencil types; and for any other drawing, `.diacraft` and `.diacraft-template`, then the OpenDocument
//!   drawing, then the draw.io diagram (never for a stencil) and the diagram inside an SVG and a PNG,
//!   then the Excalidraw scene (never for a stencil), then the VSDX types. A diagram inside a picture as the drawing's own type is followed by the diagram type.
//!
//! A kind is a label for the dialog and an extension, which for a diagram inside a picture is two parts (`drawio.svg`): [`extension_of`] reads the type a name is called by.
//! `.fodg` is never a kind: a flat drawing is saved by Save, in its own form, and Save As is not available for it. **`.otg` is**,
//! the OpenDocument drawing template the engine writes beside the `.odg` (`odgfile::SAVE_TYPES`), listed after it.
/// Every kind a Save dialog may offer, with its label. The order of the list is the order the kinds follow the drawing's own (see [`save_kinds`]). The six VSDX types are
/// named by their file-type labels, with the product's name (owner, 2026-11-23; `cargo xtask brands` lets these exact labels through, and the name
pub fn macro_twin(extension: &str) -> Option<&'static str> {
mod tests {
        // The own type of a drawing made of a draw.io diagram comes first, and is not listed twice.
        // A diagram inside a picture comes first, and the diagram type second.
            [
                "diacraft",
                "diacraft-template",
                "otg",
                "drawio",
                "drawio.svg",
                "drawio.png",
                "excalidraw",
                "vsdx",
                "vsdm",
                "vssx",
                "vssm",
                "vstx",
                "vstm"
            ]
    /// The six VSDX types are named by their file-type labels (owner, 2026-11-23), and DiaCraft's own types and the OpenDocument ones keep their names.
}
