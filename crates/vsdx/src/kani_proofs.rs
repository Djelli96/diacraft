//! Kani proof harnesses for the integer code of the VSDX writer: the place of a typed child among the unknown nodes the model writer weaves back
//! (`write::model::typed_place`) and the cap of a part of DiaCraft's (`carry::write::too_large`); and the byte code of the objects a save writes
//! (`write::objects::is_compound`, `sextet`, `too_large`, and `write::model::picture_by_bytes`); and, the numbers of the
//! comments part (`comments::number`). Run with `cargo xtask kani`
//! (`docs/development.md`, Proofs).
//!
//! **Harnesses beside the code they prove:** `theme_entries/kani_proofs.rs` (the whole numbers a theme part states).
//!
//! **Not proved by **, each with its reason: `object_number` and `greatest_number` (the last segment found by `rsplit`, the memchr trap, of names of fourteen characters and
//! more); `inline_bytes` (it reads a `RawElement`); `picture_content_type` (a match of content types); `without_object`, `Embeddings::natively` (`Ext` slots and hash sets);
//! the `Ids::fresh`, `row_of` and `gone_row` (maps keyed by strings, and a cache); the `may_be_id` and `local` (`split_once` and `rsplit`), `Frame::bound`
//! (a chain of frames of strings), `Found::look` (a hash set), `style_keys` (maps) and `shapes_with_data` (a shape list); the `ahead::reservation` (the arithmetic of a slice's
//! length: only short slices can be made, far from where it saturates) and the counters of `Ahead` (a state behind a lock that threads share).
//!
//! **Not proved:** `carry::odf_entry_name_ok` of every ASCII-case spelling of `meta.xml`, `settings.xml` and `meta.xml/` (the stand-ins): the three harnesses
//! ran CBMC out of 20 GB (two) and past 300 s (the third), three at a time, through the name's `split('/')`, `contains`, `chars` and `to_ascii_lowercase` (the string trap), though only the case of
//! each letter was symbolic; `holds::rels_of`'s `left` (one saturating subtraction inside the read of a package's relationships). The unit tests hold them.
//!
//! **Not proved here**, each with its reason: `carry::content_type_of` (CARRYVSDX; a media type of two to five characters by its kinds of character took 176 to 192 s a
//! length, past the 150 s a harness is kept under: the search of `split_once` for the slash is a scan of the text a word at a time); `read_back_failed` (every
//! failure but the two of memory is told in the error's words, `to_string`, a formatting that Kani does not finish; its unit tests hold the three cases);
//! `carry::read::copy_cost` and `Reader::spend` (CARRYVSDX; they read the table of stamps and the state of a read, which hold hash maps, the trap of
//! `docs/development.md`); the names of the carrier (`odf_entry_name_ok`, `native_entry_name_ok`, `odf_macro_name`, `odf_role_of`, `is_blob_target`: texts of up to
//! 1,024 bytes matched against a folder of ten, six reserved names and the rules of a part name, which a symbolic text of a few characters cannot reach; the unit tests
//! of `carry.rs` and of the carrier's integration tests enumerate them).

use diacraft_doc::{Passthrough, Placed, RawNode};

use crate::carry::too_large;
use crate::write::typed_place;
// ---: the objects a VSDX save writes ---
    use crate::write::is_compound;
    use crate::write::picture_by_bytes;
    use crate::write::sextet;
    use crate::write::object_too_large;
    assert!(object_too_large(len) == (len as u64 > cap));
    assert!(!object_too_large(cap as usize) && object_too_large(cap as usize + 1));
}
