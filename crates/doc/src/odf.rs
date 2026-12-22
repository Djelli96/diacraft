//! ODF's held values and kept data: what an `.odg` holds that no cell means exactly (the native-format design's §3.2 to §3.4).
//!
//! **Held values** keep a construct exactly beside the stand-in cells that can only approximate it (an ODF hatch is a fill pattern in the cells and the
//! hatch's own definition here). **Each value has a stamp of its own**, the [`Stamp`] of the cells it stands beside as the reader set them, over the cells
//! names for that value: the groups of [`HeldGroup`] only group the values, and a group may hold several. A writer
//! of ODF uses a value **while its stamp still matches**, and otherwise writes from the cells as for a new shape: a held value never overrides a cell
//! (§3.1). An edit does not drop a held value (an undo may need it); it is stale until the cells come back. The frame's value and a circle's centre form
//! carry no stamp: the pose of the shape on the page, through every enclosing group, says whether they are good.
//!
//! Everything here is **ODF's**: filled by the `.odg` reader, written by the `.odg` writer, and carried by the VSDX writer, which cannot say it. **Today the reader fills**
//! the `kept` side of a shape's, a group's and a page's slot (the attributes and the children of the element that no field reads, first part), **the document's own
//! data**: the roots of `content.xml`, `styles.xml`, `meta.xml`, `settings.xml` and the manifest ([`OdfDoc::roots`]), `mimetype`, the manifest's rows beyond those
//! the package entries carry ([`OdfDoc::manifest_rows`]), the fields of `meta.xml` that no property reads ([`OdfDoc::meta`], beside `Document::title` and `DocProps`, whose `custom`
//! list holds the user-defined fields), `settings.xml` whole ([`OdfDoc::settings`]), the font faces (`Document::fonts`, each declaration held exactly in the face's own slot), and every
//! package entry the model reads as nothing else in [`Document::parts`](crate::Document::parts), **and:** the document's `definitions`, `layers` and `styles`
//! (every style element that is no style sheet, kept whole; an automatic style of the graphic, paragraph and text families is kept as what no cell reads), a style sheet's names,
//! family, `unmapped` properties and `units`, a page's master page, layout, drawing-page style, units and stamp, a shape's `style_name`, `held` values (each with the stamp of the
//! list for that value) and `units`, a `Connection` row's glue point, a picture's `draw:image` attributes, and a text's paragraphs. These are plain data in the `odf` side of an
//! [`Ext`](crate::package::Ext) slot.
//!
//! **What the `.odg` reader puts where** (conventions of its slots; the model holds the words as it is given them):
//!
//! * [`KeptStyle::family`] is `<container>:<kind>`: the container is `common` (`office:styles`), `auto` (an `office:automatic-styles` of either part, `styles.xml`'s first) or
//!   `master` (a master page of `office:master-styles` that holds no shape, kept whole), the kind the `style:family` of a `style:style` or `style:default-style`, or the
//!   element's local name (`list-style`, `page-layout`, `master-page`, ...). A default style's name is empty.
//! * [`OdfStyle::unmapped`] is keyed `<properties element>/<attribute>` as written (`style:graphic-properties/draw:fill-hatch-name`).
//! * [`OdfShape::units`] and the other `units` lists hold a length's unit as written (`px`, `cm`) **only where no cell spells it**: the cell's own unit is the unit of the length it
//!   was read from, and another unit than the cell's, or `px`, which a cell has none for, is held here.
//! * A **held value that rests on cells and on sections** has the one stamp [`crate::stamp_all`] makes of both; a value of the Geometry group that is the kept `draw:enhanced-geometry`
//!   holds **nothing but its stamp**, the element itself staying in the shape's `kept` markup, and a plain shape's outline is an element of the shape's own name holding the outline's
//!   attributes. A value is **copied from** the shape's own element or automatic style, and not lifted out of its kept markup.

use std::sync::Arc;

use crate::package::Kept;
use crate::raw::{Passthrough, RawAttrs, RawElement};
use crate::sheet::Sheet;
use crate::stamp::{Stamp, stamp_all, stamp_cells, stamp_sections};
/// How the held values are grouped: the eight groups of native format, plan "Shared interfaces".
/// ([`Held::stamp`]) over the cells R22 names for that value, so that an edit of one cell drops the values that rest on it and no others (a colour edit
/// leaves a dash alone). The lists [`HeldGroup::cells`], [`HeldGroup::sections`] and [`HeldGroup::row_prefixes`] are what the table gives each group in
    /// A glue point's element: held on a `Connection` row and stamped by that row **whole** ([`crate::stamp::stamp_row`]: every cell the row holds, and not four
    /// that a list names), so the group names no cell and [`HeldGroup::whole_rows`] says the row.
    /// The cells the group's values rest on, in all: direct cells of the shape's sheet, stamped by [`crate::stamp::stamp_cells`]. **Empty for
    /// [`HeldGroup::Geometry`]**, whose stamp is rows, **for [`HeldGroup::Glue`]**, whose stamp is its whole row ([`HeldGroup::whole_rows`]), **and for
    /// The sections whose rows the group's values rest on, all of them, stamped by [`crate::stamp::stamp_sections`]: `FillGradient` for the fill's
    /// stops and `Geometry` for the outline. None for the groups that are cells alone, and for [`HeldGroup::Glue`], whose one row is stamped on its own
    /// ([`HeldGroup::whole_rows`]).

/// A held value: the attributes (and the child elements) of one value of a group exactly as the file had them, and the stamp of the cells it stands beside.
        .find_map(|h| h.attrs.iter().find(|(name, _)| name.rsplit(':').next() == Some(local)).map(|(_, value)| (h, value)))
}

    /// Its family (`style:family`, or the element's own kind for a list style).
    /// The properties of the style that no cell reads, exactly.
    /// area's justification and padding and writing mode, a tab stop), each exactly as the file wrote it, with the stamp of the cells of the style it stands beside
    /// spacing, an underline's colour and a style other than `solid`, a lowercase transform, a position in percent), each exactly as the file wrote it, with its own stamp
    /// The values [`OdfTextStyle::held`] holds for a paragraph or a run that names an automatic style, for a common style.
    /// The unit each length attribute of the shape was written in.
/// line-through by `Strikethru` and `DoubleStrikethrough`, and each of the others by its own cell. A group is stamped by [`crate::stamp::stamp_text_group`].
    /// other bits for [`TextGroup::Style`]), which [`crate::stamp::stamp_text_group`] does.
    /// The group of cells the value rests on: the stamp is [`crate::stamp::stamp_text_group`] of the row for it.
    /// The stamp of the paragraph's or the run's row, as read, by [`crate::stamp::stamp_text_row`]: the splice writer's key of the row (each cell's value text and
/// held styles of the rest as they were. A text made new starts with none. Where these live was left; this is
/// the place the model gives.
