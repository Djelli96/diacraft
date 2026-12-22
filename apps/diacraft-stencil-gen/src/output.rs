//! The folder the generator writes: each file under the name `<stencil id>.<first 16 hex digits of its SHA-256>.diacraft-stencil` (the naming), and the
//! table of the files, [`TABLE_NAME`].
//!
//! A run takes away the files an earlier run left of the stencils it writes, and no other file: only a file whose name is exactly a name this makes. The stencil index is
//! written into a folder of its own, [`INDEX_FOLDER`], whose `.tsv` files are all the run's.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use diacraft_engine::stencil::index::write::{FileFacts, file_name, order_name};
use sha2::{Digest, Sha256};

/// The table of the files: a header, then `id`, file name, size in bytes and SHA-256 of each file, in the order of the catalogue, divided by tabs.
pub const TABLE_NAME: &str = "files.tsv";

/// The folder of the stencil index inside the folder of a run.
pub const INDEX_FOLDER: &str = "index";

/// The end of a stencil file's name.
const SUFFIX: &str = ".diacraft-stencil";
/// How many hex digits of a file's SHA-256 its name holds.
const NAMED_DIGITS: usize = 16;

/// feature `stencil-tables`. `cargo xtask site --web` reads it and refuses a web module whose `name` section holds a function of one of them: a shipped program would then hold the tables and
/// the code that builds masters from them, which it must leave out.
pub const BUILDERS_NAME: &str = "builders.txt";

/// The modules of `diacraft_engine::stencil` that compile only with `stencil-tables`, sorted: the families' tables and builders, and the code that makes the files. A test holds this list to
/// the `#[cfg(feature = "stencil-tables")]` module lines of `crates/engine/src/stencil.rs`.
pub const BUILDER_MODULES: [&str; 45] = [
    "arrows",
    "bpmn",
    "c4",
    "chen",
    "cloud",
    "computers",
    "crows_foot",
    "decorative",
    "embellishments",
    "family_business_org",
    "family_business_process",
    "family_business_visual",
    "family_cloud",
    "family_drawing_aids",
    "family_engineering_electrical",
    "family_engineering_process",
    "family_extras",
    "family_galleries",
    "family_garden",
    "family_icons",
    "family_infographics",
    "family_kubernetes",
    "family_maps_building",
    "family_maps_services",
    "family_maps_site",
    "family_network",
    "family_residential",
    "family_schedule",
    "family_software_icons",
    "family_software_notation",
    "family_software_systems",
    "family_wireframe",
    "family_workflow",
    "files",
    "gane_sarson",
    "icon_data",
    "keywords",
    "network",
    "own_frames",
    "uml_activity",
    "uml_class",
    "uml_component",
    "uml_sequence",
    "uml_state",
    "uml_usecase",
];

/// The text of [`BUILDERS_NAME`]: a comment line, then the path of each module of [`BUILDER_MODULES`] (`diacraft_engine::stencil::arrows`), one to a line.
/// What a run wrote.
#[derive(Debug)]
pub struct Written {
    pub files: usize,
    /// The bytes of the stencil files, the table not counted.
    pub bytes: u64,
    /// What each stencil's file is, by the stencil's id.
    pub facts: HashMap<String, FileFacts>,
}

/// The SHA-256 of `bytes`, in lower-case hexadecimal.
fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// The name of the file of the stencil `id` whose digest is `digest`.
fn named(id: &str, digest: &str) -> String {
    format!("{id}.{}{SUFFIX}", digest.get(..NAMED_DIGITS).unwrap_or(digest))
}

/// The stencil a name this module makes is of: `None` for any other name.
fn stencil_of(name: &str) -> Option<&str> {
    let (id, digits) = name.strip_suffix(SUFFIX)?.rsplit_once('.')?;
    (digits.len() == NAMED_DIGITS && digits.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))).then_some(id)
}

/// Writes into `dir` the file of each stencil of `ids`, made by `build`, and the table, and takes away the files of the same stencils that an earlier run left.
pub fn write_into(dir: &Path, ids: &[&str], mut build: impl FnMut(&str) -> Result<Vec<u8>, String>) -> Result<Written, String> {
    let at = |what: &str, path: &Path, e: std::io::Error| format!("{what} {}: {e}", path.display());
    fs::create_dir_all(dir).map_err(|e| at("making the folder", dir, e))?;
    let mut table = String::from("id\tfile\tbytes\tsha256\n");
    let mut written = Written { files: 0, bytes: 0, facts: HashMap::new() };
    let mut names: HashMap<&str, String> = HashMap::new();
    for id in ids {
        let bytes = build(id)?;
        let digest = digest(&bytes);
        let name = named(id, &digest);
        let path = dir.join(&name);
        craft_atomic::atomic_write(&path, &bytes).map_err(|e| at("writing", &path, e))?;
        table.push_str(&format!("{id}\t{name}\t{}\t{digest}\n", bytes.len()));
        written.files = written.files.saturating_add(1);
        let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        written.bytes = written.bytes.saturating_add(size);
        written.facts.insert((*id).to_owned(), FileFacts { name: name.clone(), bytes: size, sha256: digest });
        names.insert(id, name);
    }
    let now: HashSet<&str> = names.values().map(String::as_str).collect();
    for entry in fs::read_dir(dir).map_err(|e| at("reading the folder", dir, e))? {
        let entry = entry.map_err(|e| at("reading the folder", dir, e))?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let ours = stencil_of(name).is_some_and(|id| names.contains_key(id));
        if ours && !now.contains(name) && entry.file_type().is_ok_and(|kind| kind.is_file()) {
            let path = entry.path();
            fs::remove_file(&path).map_err(|e| at("removing", &path, e))?;
        }
    }
    let path = dir.join(TABLE_NAME);
    craft_atomic::atomic_write(&path, table.as_bytes()).map_err(|e| at("writing", &path, e))?;
    Ok(written)
}

/// The list of the builders' modules (point 5): the file beside the stencil files that names, one to a line, each module of `diacraft_engine::stencil` that compiles only with the
pub fn builders_text() -> String {
    let mut text =
        String::from("# The modules whose code a shipped program leaves out (written by diacraft-stencil-gen; read by cargo xtask site --web).\n");
    for module in BUILDER_MODULES {
        text.push_str(&format!("diacraft_engine::stencil::{module}\n"));
    }
    text
}

/// Writes [`builders_text`] into `dir` as [`BUILDERS_NAME`].
pub fn write_builders(dir: &Path) -> Result<(), String> {
    let path = dir.join(BUILDERS_NAME);
    craft_atomic::atomic_write(&path, builders_text().as_bytes()).map_err(|e| format!("writing {}: {e}", path.display()))
}

/// Writes into `dir` the index file of each stencil of `ids`, whose text `text` gives, and the file that orders them, `order`; and takes away every other `.tsv` file of the folder.
pub fn write_index(dir: &Path, ids: &[&str], order: &str, text: impl Fn(&str) -> Result<String, String>) -> Result<(), String> {
    let at = |what: &str, path: &Path, e: std::io::Error| format!("{what} {}: {e}", path.display());
    fs::create_dir_all(dir).map_err(|e| at("making the folder", dir, e))?;
    let mut names: HashSet<String> = HashSet::new();
    for id in ids {
        let path = dir.join(file_name(id));
        craft_atomic::atomic_write(&path, text(id)?.as_bytes()).map_err(|e| at("writing", &path, e))?;
        names.insert(file_name(id));
    }
    let path = dir.join(order_name());
    craft_atomic::atomic_write(&path, order.as_bytes()).map_err(|e| at("writing", &path, e))?;
    names.insert(order_name().to_owned());
    for entry in fs::read_dir(dir).map_err(|e| at("reading the folder", dir, e))? {
        let entry = entry.map_err(|e| at("reading the folder", dir, e))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".tsv") && !names.contains(&name) && entry.file_type().is_ok_and(|kind| kind.is_file()) {
            let path = entry.path();
            fs::remove_file(&path).map_err(|e| at("removing", &path, e))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    /// The modules `crates/engine/src/stencil.rs` declares under `#[cfg(feature = "stencil-tables")]`: a line `mod x;` (or `pub mod`, `pub(crate) mod`) right after the attribute.
    fn gated_modules(source: &str) -> BTreeSet<String> {
        let lines: Vec<&str> = source.lines().map(str::trim).collect();
        let mut found = BTreeSet::new();
        for pair in lines.windows(2) {
            if pair[0] != "#[cfg(feature = \"stencil-tables\")]" {
                continue;
            }
            let declared = pair[1].strip_prefix("pub(crate) ").or_else(|| pair[1].strip_prefix("pub ")).unwrap_or(pair[1]);
            if let Some(name) = declared.strip_prefix("mod ").and_then(|rest| rest.strip_suffix(';')) {
                found.insert(name.to_owned());
            }
        }
        found
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/engine/src/stencil.rs");
        let declared = gated_modules(&std::fs::read_to_string(&path).unwrap());
        let listed: BTreeSet<String> = BUILDER_MODULES.iter().map(|m| (*m).to_owned()).collect();
        assert_eq!(listed, declared, "BUILDER_MODULES and the gated modules of {}", path.display());
        let sample = "#[cfg(feature = \"stencil-tables\")]\nmod a;\n#[cfg(feature = \"stencil-tables\")]\npub(crate) mod b;\n#[cfg(feature = \"stencil-tables\")]\nfn c() {}\nmod d;\n";
        assert_eq!(gated_modules(sample), BTreeSet::from(["a".to_owned(), "b".to_owned()]));
        assert!(paths.contains(&"diacraft_engine::stencil::family_garden") && paths.contains(&"diacraft_engine::stencil::files"), "{text}");
        let why = write_into(&dir, &["arrows", "decorative"], |id| if id == "arrows" { Ok(bytes_of(id)) } else { Err(format!("{id} is broken")) })
            .unwrap_err();
}
