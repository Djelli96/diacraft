//! What a read of an `.odg` drawing says its model holds is at least what the model keeps, **counted**, for each kind of thing a
//! drawing can repeat.
//!
//! The figure is [`diacraft_odg::ReadCost::model_bytes`]: the items the read charged (`ReadWork::items`) at the bytes an item stands for (`index::ITEM_BYTES`), and
//! the pictures' bytes. It is the engine's hold of an open drawing in the process's ledger (`OpenFile::with_model_bytes`) and, twice over, the `.odg` save's memory
//! gate (`ReadCost::save_bytes`: the caller's model and the model of the file read again), so a figure under what the model keeps lets the engine hold more than
//! it says and a save start that the process cannot finish. It was set by the growth of the process's resident size (40 to 54 bytes an item), which misses a
//! vector's room that nothing has touched; counted, a connector needed 57.4 bytes an item, a common style 56.6 and a kept hyperlink wrapper 63.6
//! Over the 54 it was.
//!
//! Here **the binary's allocator counts** (`GLOBAL` in `main.rs`): a child reads a drawing of `n` units of a kind and the same drawing with none, keeps each
//! document and its index until it is counted (the rest of the report is let go first; the engine holds the index beside the document), and prints the bytes and
//! the allocations they hold as the allocator was asked for them, the items the read charged and its figure. **The law** ([`need`]) is that the
//! figure for the units covers the bytes they keep, an eighth of them for the size classes of the app's allocator ([`CLASS_SHARE`], mimalloc) and, for each
//! allocation, the most glibc adds to one ([`BLOCK_BYTES`]): the difference of the two drawings, so that what both hold (the document, the page, the default
//! styles) is not in it. The whole of each drawing is held to the same law too.
//!
//! Each count is one more than a power of two: a vector that grows by doubling then has room for twice what it holds, the most a read leaves it. The count is
//! 16,385 where the model's caps allow it, and under them where they do not (1,000 pages) or where a unit is a part of the package (2,049 pictures, 2,049 entries,
//! 513 objects). Each unit is its own (a size, a name or a value of its own), so that nothing is shared that a drawing of many different things would not share.
//! The kinds are the shapes, texts, styles and definitions a LibreOffice drawing holds, the constructs of `model_measure.rs`' cases, and what the reader keeps
//! without modelling it.
use crate::drawing::Drawing;

/// so at most 24 bytes more for a request of 8 bytes or more (the figure). A large allocation is mapped on its own and rounded up to a page, at most
        crate::drawing::NS
        // Shapes, each of its own size.
        "rect" => page_of(&many(n, |k| format!("<draw:rect {}/>", size(k)))),
        "rect_text" => page_of(&many(n, |k| format!("<draw:rect {}><text:p>Text {k}</text:p></draw:rect>", size(k)))),
        "ellipse" => page_of(&many(n, |k| format!("<draw:ellipse {}/>", size(k)))),
        "circle" => page_of(&many(n, |k| format!("<draw:circle {}/>", size(k)))),
        "line" => page_of(&many(n, |k| format!("<draw:line {}/>", ends(k)))),
        "polygon" => page_of(&many(n, |k| {
            format!(r#"<draw:polygon {} svg:viewBox="0 0 1000 1000" draw:points="0,0 {},10 20,20 30,{}"/>"#, size(k), k % 1000, k % 999)
        })),
        "polyline" => page_of(&many(n, |k| {
            format!(r#"<draw:polyline {} svg:viewBox="0 0 1000 1000" draw:points="0,0 {},10 20,20 30,{}"/>"#, size(k), k % 1000, k % 999)
        })),
        "path" => page_of(&many(n, |k| {
            format!(r#"<draw:path {} svg:viewBox="0 0 1000 1000" svg:d="M0 0 L{} 10 C10 20 30 40 {} 60 Z"/>"#, size(k), k % 1000, k % 999)
        })),
        "custom_shape" => page_of(&many(n, |k| {
        })),
        // A custom shape whose path reads two equations of its own: the equations, compiled, and the rows of the path.
        "custom_equations" => page_of(&many(n, |k| {
        })),
        // A rectangle with a glue point of its own: a row of its `Connection` section.
        "glue_point" => page_of(&many(n, |k| {
            format!(r#"<draw:rect {}><draw:glue-point draw:id="4" svg:x="0cm" svg:y="0.5cm" draw:escape-direction="horizontal"/></draw:rect>"#, size(k))
        })),
        "text_box" => page_of(&many(n, |k| format!("<draw:frame {}><draw:text-box><text:p>Hello {k}</text:p></draw:text-box></draw:frame>", size(k)))),
        "picture" => {
        "object" => {
            let mut d = page_of(&many(n, |k| {
                format!(r#"<draw:frame {}><draw:object xlink:href="./Object {k}"/><draw:image xlink:href="./ObjectReplacements/Object {k}"/></draw:frame>"#, size(k))
        "connector" => page_of(&many(n, |k| format!(r#"<draw:connector draw:type="standard" {}/>"#, ends(k)))),
        // Connectors glued at both ends to two shapes the drawing of none holds too.
        "connector_glued" => {
                many(n, |k| format!(r#"<draw:connector draw:type="standard" {} draw:start-shape="a" draw:start-glue-point="1" draw:end-shape="b" draw:end-glue-point="3"/>"#, ends(k)))
            ))
        }
        "group" => page_of(&many(n, |k| format!("<draw:g><draw:rect {}/><draw:rect {}/></draw:g>", size(2 * k), size(2 * k + 1)))),
        "turned" => page_of(&many(n, |k| {
        })),
        // What the reader keeps without modelling it: a hyperlink's wrapper round a shape, and a shape of a kind the model has no slot for.
        "link" => page_of(&many(n, |k| format!(r#"<draw:a xlink:href="http://example.org/{k}"><draw:rect {}/></draw:a>"#, size(k)))),
        "measure" => page_of(&many(n, |k| format!(r#"<draw:measure svg:x1="{k}mm" svg:y1="1cm" svg:x2="{}mm" svg:y2="1cm"/>"#, k + 5))),
        // A shape with an attribute and an element no field reads, kept in its slot.
        "foreign_attr" => page_of(&many(n, |k| format!(r#"<draw:rect {} draw:zz-unread="{k}"/>"#, size(k)))),
        "foreign_child" => page_of(&many(n, |k| format!(r#"<draw:rect {}><draw:zz-unread draw:a="{k}"/></draw:rect>"#, size(k)))),
        // Texts: paragraphs of one text box, a span on a text style, a list, a paragraph on a paragraph style of its own.
        "paragraph" => text_box("", &many(n, |k| format!("<text:p>Paragraph {k}</text:p>"))),
        "span" => text_box(
        ),
        "list" => text_box("", &many(n, |k| format!("<text:list><text:list-item><text:p>One {k}</text:p></text:list-item></text:list>"))),
        "paragraph_style" => text_box(
            &many(n, |k| format!(r#"<style:style style:name="P{k}" style:family="paragraph"><style:paragraph-properties fo:margin-left="{k}mm"/></style:style>"#)),
            &many(n, |k| format!(r#"<text:p text:style-name="P{k}">p</text:p>"#)),
        ),
        // Styles: a common style named by a rectangle, an automatic style of a rectangle's own, and one that casts a shadow.
        "style_common" => Drawing::a4()
            .common(&many(n, |k| format!(r##"<style:style style:name="s{k}" style:family="graphic"><style:graphic-properties draw:fill-color="#{k:06x}"/></style:style>"##)))
            .page(&many(n, |k| format!(r#"<draw:rect draw:style-name="s{k}" {}/>"#, size(k)))),
        "style_auto" => Drawing::a4()
            .page(&many(n, |k| format!(r#"<draw:rect draw:style-name="gr{k}" draw:layer="layout" {}/>"#, size(k)))),
        "shadow" => Drawing::a4()
            .page(&many(n, |k| format!(r#"<draw:rect draw:style-name="gr{k}" {}/>"#, size(k)))),
        // Definitions of `office:styles`, which the model holds whether or not a style names them.
        "gradient" => {
        "hatch" => Drawing::a4()
            .page(""),
        "dash" => Drawing::a4()
            .common(&many(n, |k| {
                format!(r#"<draw:stroke-dash draw:name="D{k}" draw:style="rect" draw:dots1="1" draw:dots1-length="0.{}cm" draw:distance="0.2cm"/>"#, 1 + k % 9)
            }))
            .page(""),
        "marker" => Drawing::a4().common(&many(n, |k| format!(r#"<draw:marker draw:name="M{k}" svg:viewBox="0 0 20 30" svg:d="M10 0L0 30H{} 0z"/>"#, k % 1000))).page(""),
        // The document: pages, each with a rectangle; master pages, each named by a page; layers; font faces; package entries; user-defined fields.
        "page" => (0..n).fold(Drawing::a4(), |d, k| d.page(&format!("<draw:rect {}/>", size(k)))),
        "page_empty" => (0..n).fold(Drawing::a4(), |d, _| d.page("")),
        "master_page" => {
        "layer" => {
        "font_face" => Drawing {
            fonts: many(n, |k| format!(r#"<style:font-face style:name="F{k}" svg:font-family="'Family {k}'"/>"#)),
            ..Drawing::a4().page("")
        },
        "package_entry" => {
        "formula_long" => Drawing::a4()
            .page(&many(n, |k| format!(r#"<draw:rect draw:style-name="gr{k}" {}/>"#, size(k)))),
        "formula_nodes" => Drawing::a4()
            .page(&many(n, |k| format!(r#"<draw:rect draw:style-name="gr{k}" {}/>"#, size(k)))),
        "text_long" => page_of(&many(n, |k| {
            format!("<draw:frame {}><draw:text-box><text:p>{}</text:p></draw:text-box></draw:frame>", size(k), long_text(64 * 1024, k))
        })),
        "kept_long" => page_of(&many(n, |k| format!(r#"<draw:rect {}><draw:zz-unread>{}</draw:zz-unread></draw:rect>"#, size(k), long_text(1024 * 1024, k)))),
        "user_defined" => Drawing {
            meta: Some(meta_of(&many(n, |k| format!(r#"<meta:user-defined meta:name="Field {k}" meta:value-type="string">value {k}</meta:user-defined>"#)))),
            ..Drawing::a4().page("")
        },
        other => panic!("no kind {other}"),
    }
}

/// Reads `bytes`, and counts what the document and its index keep: whether it read, the bytes and the allocations kept, the items and the figure.
        .args(["--exact", "memory_counted::counted_child", "--ignored", "--nocapture", "--test-threads=1"])
