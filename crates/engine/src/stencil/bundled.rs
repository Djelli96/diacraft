//! **Bundled stencils** (to -8): `.diacraft-stencil` files that the program holds inside itself and opens by their ids, as it opens a built-in stencil
//! (`stencil.open {id}`). [`BUNDLED`] is the table of them, and a row is all that More Shapes, `stencil.list` and a template need before a person opens one. 0.2.7 changes where a
//! row's bytes come from and nothing else. A bundled stencil is never saved over, and it is listed as built in, so closing its title closes it as a built-in one.
//!
//! **The bytes are the files of `assets/stencils/`**, which the generator in `crates/engine/tests/it/garden_art.rs` makes. Tests hold each row to its file and to the number of
//! masters the file holds.

use super::tree::{self, Folder};

/// One bundled stencil.
#[derive(Debug)]
pub struct Bundled {
    /// The id `stencil.open`, `stencil.list`, a template and a drawing name it by.
    pub id: &'static str,
    /// The title the Shapes window shows: no other stencil's.
    pub title: &'static str,
    /// The folder of More Shapes it stands in.
    pub folder: &'static Folder,
    /// How many masters its file holds, which a listing says before the file is read.
    pub masters: usize,
    /// The whole file.
    pub bytes: &'static [u8],
}

const CROPS_FLOWERS: &[u8] = include_bytes!("../../../../assets/stencils/crops-flowers.diacraft-stencil");
const CROPS_FIELD_FIBRE: &[u8] = include_bytes!("../../../../assets/stencils/crops-field-fibre.diacraft-stencil");
const CROPS_KITCHEN_GARDEN: &[u8] = include_bytes!("../../../../assets/stencils/crops-kitchen-garden.diacraft-stencil");
const CROPS_VEGETABLES: &[u8] = include_bytes!("../../../../assets/stencils/crops-vegetables.diacraft-stencil");
const CROPS_FRUIT: &[u8] = include_bytes!("../../../../assets/stencils/crops-fruit.diacraft-stencil");
const ELECTRICAL_CLIPART: &[u8] = include_bytes!("../../../../assets/stencils/residential-electrical-clipart.diacraft-stencil");

/// The bundled stencils, in the order a listing offers them.
pub static BUNDLED: [Bundled; 6] = [
    // The 250 crops of Open Crop Icons in five stencils (owner, 2026-12-03). The three left out of the 253 (Cannabis, Hemp, Psilocybin Mushroom) are in none, and there is no
    // `openfarm-crops`: a drawing that lists it is told that a name was not opened.
    Bundled { id: "crops-flowers", title: "Flowers", folder: &tree::MAPS, masters: 13, bytes: CROPS_FLOWERS },
    Bundled { id: "crops-field-fibre", title: "Field and Fibre Crops", folder: &tree::MAPS, masters: 16, bytes: CROPS_FIELD_FIBRE },
    Bundled { id: "crops-kitchen-garden", title: "Kitchen Garden", folder: &tree::MAPS, masters: 92, bytes: CROPS_KITCHEN_GARDEN },
    Bundled { id: "crops-vegetables", title: "Vegetables", folder: &tree::MAPS, masters: 103, bytes: CROPS_VEGETABLES },
    Bundled { id: "crops-fruit", title: "Fruit", folder: &tree::MAPS, masters: 26, bytes: CROPS_FRUIT },
    Bundled {
        id: "residential-electrical-clipart",
        title: "Residential Electrical Clipart",
        folder: &tree::ELECTRICAL,
        masters: 11,
        bytes: ELECTRICAL_CLIPART,
    },
];

/// The longest id a caller's text is compared as.
const MAX_ID_BYTES: usize = 128;

/// The bundled stencil of the id `key`, in any case, with white space round it.
pub fn find(key: &str) -> Option<&'static Bundled> {
    if key.len() > MAX_ID_BYTES {
        return None;
    }
    let wanted = key.trim();
    BUNDLED.iter().find(|row| row.id.eq_ignore_ascii_case(wanted))
}

/// What a listing says of a bundled stencil whether or not it is open: `{id, name, builtin: true, bundled: true, category, category_path}`.
pub(super) fn listing_json(row: &Bundled) -> serde_json::Value {
    serde_json::json!({
        "id": row.id,
        "name": row.title,
        "builtin": true,
        "bundled": true,
        "category": row.folder.category().name,
        "category_path": tree::path_json(row.folder),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use std::path::Path;

    use super::*;

    #[test]
    fn the_bundled_stencils_have_their_ids_titles_and_folders() {
        let ids: Vec<&str> = BUNDLED.iter().map(|b| b.id).collect();
        assert_eq!(
            ids,
            ["crops-flowers", "crops-field-fibre", "crops-kitchen-garden", "crops-vegetables", "crops-fruit", "residential-electrical-clipart"]
        );
        let titles: Vec<&str> = BUNDLED.iter().take(5).map(|b| b.title).collect();
        assert_eq!(titles, ["Flowers", "Field and Fibre Crops", "Kitchen Garden", "Vegetables", "Fruit"]);
        assert_eq!(BUNDLED.iter().take(5).map(|b| b.masters).collect::<Vec<_>>(), [13, 16, 92, 103, 26]);
        for row in &BUNDLED {
            assert_eq!(find(&format!("  {}  ", row.id.to_uppercase())).map(|b| b.id), Some(row.id));
            assert!(!super::super::stencils().iter().any(|s| s.id == row.id || s.name == row.title), "{}: its id and title are its own", row.id);
            // Nor a title a built-in family keeps for a stencil of its own.
            assert!(
                [row.id, row.title].iter().all(|key| super::super::find_stencil(key).is_none()),
                "{}: no built-in stencil is meant by it",
                row.id
            );
            assert_eq!(BUNDLED.iter().filter(|other| other.title == row.title).count(), 1, "{}", row.id);
        }
        assert!(find("no-such").is_none() && find(&"x".repeat(MAX_ID_BYTES + 1)).is_none());
    }

    #[test]
    fn every_bundled_file_is_a_stencil_that_holds_the_masters_its_row_says() {
        for row in &BUNDLED {
            let read = crate::nativefile::read_native(row.bytes, &diacraft_native::Limits::default()).unwrap();
            assert_eq!(read.opened.kind, diacraft_native::Kind::Stencil, "{}", row.id);
            assert_eq!(read.doc.masters.len(), row.masters, "{}: its row says how many masters its file holds", row.id);
        }
    }

    /// A row names a file of `assets/stencils/`, and the program holds that file: neither a missing file nor another one passes.
    #[test]
    fn the_bundled_bytes_are_the_files_of_assets() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/stencils");
        for row in &BUNDLED {
            let path = assets.join(format!("{}.diacraft-stencil", row.id));
            let file = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert!(
                file == row.bytes,
                "{}: the program holds another file than {}: change its include_bytes! in stencil/bundled.rs",
                row.id,
                path.display()
            );
        }
    }
}
