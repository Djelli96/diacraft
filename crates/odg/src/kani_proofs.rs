//! Kani proof harnesses for the byte code of DiaCraft's document file in an `.odg` package: the charge of a picture before its base64 text is decoded
//! (`body::picture_bytes`); the glue of the (`glue_box`, `past_frame_point`); and what the
//! model writer charges and declares of kept markup (`bounded`, `node_total` of a text, `head_total`, `Left::plus`, `need_of`, `declared_by`); and,
//! the law of the memory tests (`read::cost::held`, `slot`, `priced`), the charge of a text (`read::cost::text`, the codec's), what a read cost (`index::ReadCost`), a group's own entry of the document file
//! (`docfile::is_group_entry`), a field's text an element holds (`runs::model::field_text_ok`), and a held length's unit and a connector's type
//! as read (`lengths::unit_of_suffix`, `unit_of_word`, `shapes::asread::type_agrees`); and, the display a layer the save adds is written with and
//! the flags the reader takes back from it (`write::layers::NewLayer::display`, `read::layers::display_flags`), and the links of a shape put through the numbers of the
//! style sheets a document file restores (`ext::docfile::styleids::map_links`); and, the row of a layer that decides its flags and the flags
//! a layer of the layer set is written with (`write::layers::deciding`, `write::model::layer_set::chosen_flags`, taken out of `chosen`; `declared_flags` reads
//! `draw:display` by the reader's rule, `read::layers::display_flags`, now), the font size written (`write::runs::written_size`) and a negative length
//! (`ext::odf14::negative`), and the display forms of a fill (`write::fx::hatch_form`, `stipple_share`, `mixture`, `odf_angle_tenths`,
//! `GradientKey::lo_scale`, which is `lo_scale_of` the reader shares against `layout`), and a comment's text measured against its room and the places of a page's annotations after a save (
//! `read::comments::Sink`, `write::comments::counts_after`, taken out of `places_after`). Run with `cargo xtask kani` (`docs/development.md`, Proofs).
//!
//! **Harnesses beside the code they prove**, in a child module of it: `read/units/kani_proofs.rs` (a stated date and time), `read/connectors/kani_proofs.rs` (the standard glue points named by
//! place, the ids of a shape's own points, a line's point on the page), `read/custom/kani_proofs.rs` (a geometry that stops the reader before its glue points) and `write/groups/kani_proofs.rs`
//! (a group's frame against its members' box). `index.rs`, `read/shapes.rs`, `write/poly.rs` and `write/shapes.rs` hold theirs inline. **Not proved:** `ext::payload::Glue::parse` (a token split at
//! its colons, parsed and unescaped into a `String`: CBMC runs past its time or its memory on one symbolic character, the colons at places it knows included). The unit tests hold it.
//!
//! **Not proved:** `write::zero::plain_field_text` (its search for two spaces, `str::contains` of a text, ran past 300 s for every text of three
//! bytes, of four bytes of four kinds, and with one symbolic byte of a character of two or three bytes); `zero::pair_refreshed` and `land` (a hash map of anchors);
//! `text::refreshed_field` (searches of a text); `odf14::zero_of` (`format!` and a search from the end), `refused_property` (`split_once`), `Namer::give` (a hash set);
//! `styleids::number`, `newstyles::places_of` and `markup_links` (hash maps and a document); the `shadow_blur_op` (it reads a sheet and the ops of a style),
//! `GradientKey::valid` (its conditions are the law; the round trip of a name it guards is a string's, `of_name`, which the exhaustive unit test holds) and the name codecs.
//! The numbering of the comments in `read::comments::finish` and `doc`'s `Comments::apply_threads` (hash maps and sets: the futex trap).
//!
//! **Not proved:** `asread::entry_name_ok` again (the string trap, no new idea); `write::layers::PageLayers::of` and `layers_text`'s total
//! (rows of names in hash maps, and escaped strings), `layers::reflagged` (names of sections); `canon::is_carrier` and the splitting of a list of names (strings, `split`); `styleids::number`,
//! `newstyles::places_of` and `markup_links` (hash maps and sets, and a document).
//!
//! **Not proved:** `text::model::drop_crossing` (three covers, and then two, ran CBMC out of 20 GB alone: the sort and the `retain` of a vector of
//! covers, which hold their tags as strings, are copies at places the solver does not know); the names of DiaCraft's entries and of the parts it carries (`items::entry_name_ok`,
//! `vsdx_part_name_ok`, `native_part_name_ok`, `asread::entry_name_ok`: `split('/')`, `contains`, `chars` and `to_ascii_lowercase` of a name, the string trap, which ran the VSDX
//! crate's `odf_entry_name_ok` out of 20 GB with only the case of each letter symbolic), `items::is_macro_part` (a `Part`, and the lower case of its name), `media_for_blob`
//! (`split_once`, the memchr trap) and the caps of the carried entries (comparisons inline in the walk of the parts); `field_element` (a text filtered by Unicode's blanks, collected and
//! put in upper case); `match_held` (hash maps); `ModelRows::of`'s charge, `cover_limit`, `list_limit` (a saturating expression each, in the writer's state); `Builder::chars` (`find`
//! of two characters in a builder of paragraphs); `Spaces::shown` (a saturating add); `Pfx::attr` (`format!`), `attr_ns` (`is_qname`), `walked` (an
//! `OdfShape`'s held values with kept nodes: the drop of a type that holds itself). The unit tests hold them.
//!
//! **Not proved here:** `node_total` of an element (a `RawElement` holding one text ran CBMC out of 20 GB); `is_qname` and `container_of` (`split_once`, the memchr trap,
//! and `is_ncname`'s Unicode classes); `declaration_ok` (namespaces of 36 characters and more); `compound_class` (its class is written with `format!`, which Kani does not finish;  the checks are the VSDX writer's `is_compound`, proved there);
//! `resolve`, `held::attribute` (names and paths matched as text); `Walk::object` (a walk of shapes and a set of
//! names); the knots of `route::quadratic_controls` (a closure inside the parse of a formula's text); the size sum of `kept_markup` (inline in a method of the editor). Their unit
//! tests hold them.
/// for each length, one to four** (five took 124 s alone, 171 s in `cargo xtask kani` at load 28, and timed out at 300 s at load about 45, so it was dropped; six
/// and seven ran out of 20 GB beside the others; the unit test
// --- Glue points ---

/// `glue_row_beside`, for **every** glue id and either flip: it is its own inverse (the writer uses it both ways, as `glue_id`, and `glue_id` of the row
/// it reads is the id again); it takes the four standard ids onto the four standard rows and every other id to itself, so no two ids name one row; beside no flip it is
    use crate::read::{glue_row, glue_row_beside};
    use crate::write::glue_id;
    assert!(glue_id(row, flipped) == id && glue_id(id, flipped) == row);
    use crate::read::own_glue_row;
}
/// into (-180, 180] through `rem_euclid`, and Kani's model of the float remainder is not bounded by the divisor (`docs/development.md`, Proofs); the unit tests hold it.
// --- What a model writer may write of kept markup (`write/model`) ---
    let within = crate::write::bounded(nodes.iter(), cap);
    assert!(within == (cost(a) + cost(b) <= cap));
    assert!(!crate::write::bounded(nodes.iter().take(1), 0));
// ---: the model writer's kept markup and the glue of a frame ---

    use crate::write::{bounded, node_total};
    use crate::write::head_total;
    use crate::write::Left;
    use crate::write::{Need, need_of};
/// `declared_by` of every name of `N` characters of [`DECLARATION_KINDS`]: the default namespace (`""`) for `xmlns`; the prefix after `xmlns:` for a name that
/// begins with it, as the `.odg` reader reads a declaration (`read/names.rs`, `ns.rs`: **`xmlns:` with nothing after it is read as declaring the default namespace too**, which XML
/// Namespaces would not have, since a qualified name has a local part; the report of asks for a ruling, and the writer's callers refuse such a name as no qualified name
    use crate::write::declared_by;
    use crate::write::past_frame_point;
// ---: the law of the memory tests, what a read cost, a group's entry, the crossing of held text elements, the
// units and the route type of a shape as read ---
    // (a probe: the copy of the seven bytes differed from them where `from_utf8` was proved to succeed).
    use crate::write::field_text_ok;
    use crate::read::units::LenUnit;
    use crate::write::lengths::{unit_of_suffix, unit_of_word, unit_suffix};
    use crate::write::type_agrees;
    use crate::read::layers::display_flags;
    use crate::write::NewLayer;
    use crate::ext::docfile::map_links;
    use crate::write::deciding;
    use crate::write::chosen_flags;
    use crate::write::runs::{LEAST_FONT_SIZE, written_size};
    use crate::write::fx::{hatch_form, stipple_share};
    use crate::write::fx::mixture;
    use crate::write::fx::mixture;
    use crate::write::fx::odf_angle_tenths;
    use crate::write::fx::{GradientKey, MOST_STOPS, Stop};
    use crate::read::comments::Sink;
    use crate::write::counts_after;
