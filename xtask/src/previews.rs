//! `cargo xtask previews [--check]`: the pictures of the templates on the New screen, drawn from their recipes by the generator
//! `apps/diacraft-stencil-gen` (`previews`), which this runs through cargo (xtask depends on no engine crate).
//!
//! * With no flag: **the one command that writes the pictures again**: each recipe of [`RECIPES`] drawn into `<template>.png` of [`PICTURES`], the pictures no
//!   recipe draws taken away, and the table the window reads them from, [`TABLE`], written. Run it after a change of a recipe, and commit the folder and the
//!   table. It refuses, writing nothing, when the pictures together pass the cap of the generator (600,000 bytes).
//! * `--check`: writes nothing, and fails, naming each, on a picture that is missing or stale (another picture than its recipe draws, within a shade of the
//!   renderer's soft edges), a picture no recipe draws, a table that is not the recipes' (a changed recipe has another digest), and pictures past the cap. A
//!   step of `ci`.
//!
//! The generator is built with no `CRAFT_FONTS_DIR`, as for `stencils`: the pictures draw no words, and nothing else of them depends on the machine's fonts.
pub const TABLE: &str = "crates/ui-egui/src/template_previews/table.rs";
    Write,
mod tests {
    #![allow(clippy::unwrap_used)]

                "/repo/crates/ui-egui/src/template_previews/table.rs"
    /// The table sits two folders under the crate, so its `include_bytes!` paths start `../../previews/`: the paths of the constants must keep it so.
    #[test]
    fn the_table_is_two_folders_below_the_crate_that_holds_the_pictures() {
        let crate_dir = Path::new(PICTURES).parent().unwrap();
        assert_eq!(Path::new(TABLE).parent().unwrap().parent().unwrap().parent().unwrap(), crate_dir);
    }
}
