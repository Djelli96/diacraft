//! What only the build asks of the stencil index: the order of its files and their pack. `build.rs` compiles this file by its path, beside
//! `format.rs`; the program only unpacks, so the engine compiles it for its tests alone, which hold the pack to what it unpacks.

use std::fmt::Write as _;

use super::format::{BOUNDARY, MAX_STENCILS, records};

/// The order of the stencils: one id on each line.
pub(crate) fn parse_order(text: &str) -> Result<Vec<String>, String> {
    let ids: Vec<String> = records(text)?
        .into_iter()
        .map(|(at, line)| {
            if line.contains(['\t', ' ', '/', '\\', '<', '>', '=']) {
                Err(format!("line {at}: no stencil id: {line:?}"))
            } else {
                Ok(line.to_owned())
            }
        })
        .collect::<Result<_, _>>()?;
    if ids.len() > MAX_STENCILS {
        return Err(format!("more than {MAX_STENCILS} stencils"));
    }
    Ok(ids)
}

/// The pack of the files: each, in the order given, after a line that names it.
pub fn pack(files: &[(String, String)]) -> String {
    let mut out = String::new();
    for (id, text) in files {
        let _ = writeln!(out, "{BOUNDARY}\t{id}");
        out.push_str(text);
        if !text.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}
