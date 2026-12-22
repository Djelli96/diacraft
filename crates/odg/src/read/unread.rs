//! What the document's containers hold that no field of the model reads (the native-format design's §3.4, "Elements kept whole"): `office:scripts`, a child of
//! `office:body`, `office:drawing`, `office:master-styles` or a layer set that is not one this reader knows, and the attributes of those containers. A master page that holds no shape is
//! no longer among them: it is kept whole, as a style of the family `master:master-page` (`pages.rs`), so that a copy writes it back where it stood. A `.diacraft` file keeps
//! no original, so **whatever the model does not hold is lost the day a drawing opened from an `.odg` is saved as one**.
//!
//! # Where it goes
//!
//! * **A container's attributes** (the namespace declarations among them) are in `OdfDoc.roots`, as the roots' are, under the key `<part>/<element>/<element>`: the part's name, then the
//!   names of the elements down to the container, as written (`content.xml/office:body/office:drawing`). The roots' own keys are the part's name alone.
//! * **A child** that no field reads is in `OdfDoc.kept`, whole, inside **one element for each container it stands in, nested from the root of its part**, the element of the root first
//!   (`office:document-content`, `office:document-styles`, the manifest's keys of `roots` say which part). The element a container is made as holds no attribute, but for a master page,
//!   which holds its `style:name` (the one attribute that says which master page it is); its only child is the next container, or the child that is kept. The entry's place is the number
//!   of children of the innermost container that the reader read and that came before the one kept, so that a writer puts it back among them where it was.
//!
//! A flat drawing holds none of it: it has no package to be saved as a `.diacraft` file from, and its root holds both parts' children.
//!
//! # Cost
//!
//! Each entry is charged before it is made, by the items and bytes of the element kept ([`super::shapes::element_cost`]) and of the elements round it.

use super::Reader;
use super::shapes::{element_cost, raw_element};
use crate::error::OdgError;
        .saturating_add(super::cost::text(bytes).div_ceil(super::ITEM_BYTES));
    r.take_items(ENTRY.saturating_add(el.attrs.len().saturating_mul(2)).saturating_add(super::cost::text(bytes).div_ceil(super::ITEM_BYTES)))?;
