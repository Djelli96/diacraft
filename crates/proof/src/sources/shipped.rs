//! Where the language packs of an installed DiaCraft are, from the place of the running program.

use std::path::{Path, PathBuf};

/// The folders that may hold the packs beside a program, in the order they are looked for: beside the program itself (the Windows downloads, the Linux archive's folder
/// and a development build), under `../share/diacraft` (a Linux package, an AppImage and `install.sh`), and in the resources of the macOS application, from the app's
/// program and from the command line beside the app.
const BESIDE: [&str; 4] =
    ["language-packs", "../share/diacraft/language-packs", "../Resources/language-packs", "DiaCraft.app/Contents/Resources/language-packs"];

/// The first of the folders beside a program in `program_dir` that is there, or none.
pub fn packs_beside(program_dir: &Path) -> Option<PathBuf> {
    BESIDE.iter().map(|folder| program_dir.join(folder)).find(|folder| folder.is_dir())
}

/// The packs of the running program, for [`crate::Sources::set_folders`]. None in a browser, and where the download or the build has none (an MCP bundle).
pub fn installed_packs_dir() -> Option<PathBuf> {
    if cfg!(target_arch = "wasm32") {
        return None;
    }
    let program = std::env::current_exe().ok()?;
    packs_beside(program.parent()?)
}
