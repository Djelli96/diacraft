//! The parts that are the same in every deck, the lists that name its slides, and how a text is put into a part.

use std::fmt;
use std::fmt::Write as _;

use super::{SLIDE_HEIGHT, SLIDE_WIDTH, slide};

const P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const OPC_RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const TYPES: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
pub(crate) const DECL: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
pub(crate) const GROUP: &str = r#"<p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>"#;
const COLOR_MAP: &str = r#"<p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>"#;
pub(crate) const USE_MASTER: &str = "<p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>";

/// The relationships of the presentation that come before its slides': the master, the presentation properties and the theme.
const BEFORE_SLIDES: usize = 3;

pub(crate) fn write_text(out: &mut String, words: fmt::Arguments<'_>) {
    // Writing to a String is infallible; formatting introduces no write error.
    let _ = out.write_fmt(words);
}

/// `text` as the content of an element, with a space for each character XML cannot hold. A carriage return is a reference: as it is, a reader takes it for a line feed.
pub(crate) fn content(text: &str) -> String {
    escaped(text, false)
}

/// `text` as the value of an attribute in double quotes: as [`content`], with a tab and a line feed as references too, which a reader would take for spaces.
pub(crate) fn attribute(text: &str) -> String {
    escaped(text, true)
}

fn escaped(text: &str, attribute: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\r' => out.push_str("&#13;"),
            '"' if attribute => out.push_str("&quot;"),
            '\t' if attribute => out.push_str("&#9;"),
            '\n' if attribute => out.push_str("&#10;"),
            c if diacraft_container::xml::xml_char(c) => out.push(c),
            _ => out.push(' '),
        }
    }
    out
}

/// `[Content_Types].xml` of a deck of `slides` slides, with the part of custom properties when there is one.
pub(crate) fn content_types(slides: usize, custom: bool) -> String {
    let mut xml = format!(
        r#"{DECL}<Types xmlns="{TYPES}"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/>"#,
    );
    for (name, kind) in [
        ("/ppt/presentation.xml", "presentationml.presentation.main"),
        ("/ppt/presProps.xml", "presentationml.presProps"),
        ("/ppt/slideMasters/slideMaster1.xml", "presentationml.slideMaster"),
        ("/ppt/slideLayouts/slideLayout1.xml", "presentationml.slideLayout"),
        ("/ppt/theme/theme1.xml", "theme"),
        ("/docProps/app.xml", "extended-properties"),
    ] {
        override_type(&mut xml, name, kind);
    }
    if custom {
        override_type(&mut xml, "/docProps/custom.xml", "custom-properties");
    }
    for n in 1..=slides {
        override_type(&mut xml, &format!("/ppt/slides/slide{n}.xml"), "presentationml.slide");
    }
    xml.push_str(r#"<Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/></Types>"#);
    xml
}

fn override_type(out: &mut String, name: &str, kind: &str) {
    write_text(out, format_args!(r#"<Override PartName="{name}" ContentType="application/vnd.openxmlformats-officedocument.{kind}+xml"/>"#));
}

/// The parts every deck has but its slides and its properties, by name.
pub(crate) fn fixed_parts(slides: usize, custom: bool) -> [(&'static str, String); 9] {
    [
        ("/_rels/.rels", package_relationships(custom)),
        ("/ppt/presentation.xml", presentation(slides)),
        ("/ppt/_rels/presentation.xml.rels", presentation_relationships(slides)),
        ("/ppt/presProps.xml", format!(r#"{DECL}<p:presentationPr xmlns:p="{P}"/>"#)),
        ("/ppt/slideMasters/slideMaster1.xml", master()),
        (
            "/ppt/slideMasters/_rels/slideMaster1.xml.rels",
            relationships([(1, "slideLayout", "../slideLayouts/slideLayout1.xml".to_owned()), (2, "theme", "../theme/theme1.xml".to_owned())]),
        ),
        ("/ppt/slideLayouts/slideLayout1.xml", layout()),
        ("/ppt/slideLayouts/_rels/slideLayout1.xml.rels", relationships([(1, "slideMaster", "../slideMasters/slideMaster1.xml".to_owned())])),
        ("/ppt/theme/theme1.xml", theme()),
    ]
}

fn relationships(rows: impl IntoIterator<Item = (usize, &'static str, String)>) -> String {
    let mut xml = format!(r#"{DECL}<Relationships xmlns="{OPC_RELS}">"#);
    for (id, kind, target) in rows {
        write_text(&mut xml, format_args!(r#"<Relationship Id="rId{id}" Type="{R}/{kind}" Target="{target}"/>"#));
    }
    xml.push_str("</Relationships>");
    xml
}

fn package_relationships(custom: bool) -> String {
    let custom =
        if custom { format!(r#"<Relationship Id="rId4" Type="{R}/custom-properties" Target="docProps/custom.xml"/>"#) } else { String::new() };
    format!(
        r#"{DECL}<Relationships xmlns="{OPC_RELS}"><Relationship Id="rId1" Type="{R}/officeDocument" Target="ppt/presentation.xml"/><Relationship Id="rId2" Type="{OPC_RELS}/metadata/core-properties" Target="docProps/core.xml"/><Relationship Id="rId3" Type="{R}/extended-properties" Target="docProps/app.xml"/>{custom}</Relationships>"#,
    )
}

fn presentation_relationships(slides: usize) -> String {
    let before = [
        (1, "slideMaster", "slideMasters/slideMaster1.xml".to_owned()),
        (2, "presProps", "presProps.xml".to_owned()),
        (3, "theme", "theme/theme1.xml".to_owned()),
    ];
    relationships(before.into_iter().chain((1..=slides).map(|n| (slide_relationship(n), "slide", format!("slides/slide{n}.xml")))))
}

/// The relationships of slide `n`: its layout and its picture.
pub(crate) fn slide_relationships(n: usize) -> String {
    relationships([(1, "slideLayout", "../slideLayouts/slideLayout1.xml".to_owned()), (2, "image", format!("../media/image{n}.png"))])
}

/// The number in the `Id` of the presentation's relationship to slide `n`, from 1.
pub(crate) fn slide_relationship(n: usize) -> usize {
    n.saturating_add(BEFORE_SLIDES)
}

/// The `id` of slide `n`, from 1, in the presentation's list: 256 for the first.
pub(crate) fn slide_id(n: usize) -> usize {
    n.saturating_add(255)
}

/// The start of the root element `name` of a part under `/ppt`, up to its own attributes.
pub(crate) fn root(name: &str) -> String {
    format!(r#"{DECL}<p:{name} xmlns:a="{A}" xmlns:r="{R}" xmlns:p="{P}""#)
}

fn presentation(slides: usize) -> String {
    let mut xml = root("presentation");
    xml.push_str(r#"><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst><p:sldIdLst>"#);
    for n in 1..=slides {
        write_text(&mut xml, format_args!(r#"<p:sldId id="{}" r:id="rId{}"/>"#, slide_id(n), slide_relationship(n)));
    }
    write_text(
        &mut xml,
        format_args!(r#"</p:sldIdLst><p:sldSz cx="{SLIDE_WIDTH}" cy="{SLIDE_HEIGHT}"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>"#),
    );
    xml
}

/// The slide master: a white background, the title's place and the text styles.
fn master() -> String {
    let root = root("sldMaster");
    let title = slide::title_place("Title Placeholder 1", r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom>"#);
    let first_level = |size: u32, face: &str| {
        format!(
            r#"<a:lvl1pPr algn="l"><a:defRPr sz="{size}"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill><a:latin typeface="+{face}-lt"/><a:ea typeface="+{face}-ea"/><a:cs typeface="+{face}-cs"/></a:defRPr></a:lvl1pPr>"#,
        )
    };
    let (title_style, body_style) = (first_level(slide::TITLE_SIZE, "mj"), first_level(1800, "mn"));
    format!(
        r#"{root}><p:cSld><p:bg><p:bgPr><a:solidFill><a:schemeClr val="bg1"/></a:solidFill><a:effectLst/></p:bgPr></p:bg><p:spTree>{GROUP}{title}</p:spTree></p:cSld>{COLOR_MAP}<p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst><p:txStyles><p:titleStyle>{title_style}</p:titleStyle><p:bodyStyle>{body_style}</p:bodyStyle><p:otherStyle>{body_style}</p:otherStyle></p:txStyles></p:sldMaster>"#,
    )
}

/// The one slide layout: a title and nothing else.
fn layout() -> String {
    let root = root("sldLayout");
    let title = slide::title_place("Title 1", "");
    format!(r#"{root} type="titleOnly" preserve="1"><p:cSld name="Page"><p:spTree>{GROUP}{title}</p:spTree></p:cSld>{USE_MASTER}</p:sldLayout>"#)
}

/// The theme: colours of DiaCraft's own, a face most computers have, plain fills and lines, no effects.
fn theme() -> String {
    let mut xml = format!(r#"{DECL}<a:theme xmlns:a="{A}" name="DiaCraft"><a:themeElements><a:clrScheme name="DiaCraft">"#);
    for (role, color) in [
        ("dk1", "141B22"),
        ("lt1", "FFFFFF"),
        ("dk2", "324351"),
        ("lt2", "ECF0F1"),
        ("accent1", "216F80"),
        ("accent2", "8D523A"),
        ("accent3", "3D794E"),
        ("accent4", "514788"),
        ("accent5", "87631F"),
        ("accent6", "417A92"),
        ("hlink", "115FB6"),
        ("folHlink", "605087"),
    ] {
        write_text(&mut xml, format_args!(r#"<a:{role}><a:srgbClr val="{color}"/></a:{role}>"#));
    }
    xml.push_str(r#"</a:clrScheme><a:fontScheme name="DiaCraft">"#);
    for role in ["majorFont", "minorFont"] {
        write_text(&mut xml, format_args!(r#"<a:{role}><a:latin typeface="Arial"/><a:ea typeface=""/><a:cs typeface=""/></a:{role}>"#));
    }
    let fill = r#"<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>"#;
    let fills = fill.repeat(3);
    write_text(&mut xml, format_args!(r#"</a:fontScheme><a:fmtScheme name="DiaCraft"><a:fillStyleLst>{fills}</a:fillStyleLst><a:lnStyleLst>"#));
    for width in [6_350, 12_700, 19_050] {
        write_text(&mut xml, format_args!(r#"<a:ln w="{width}">{fill}</a:ln>"#));
    }
    let effects = "<a:effectStyle><a:effectLst/></a:effectStyle>".repeat(3);
    write_text(
        &mut xml,
        format_args!(
            "</a:lnStyleLst><a:effectStyleLst>{effects}</a:effectStyleLst><a:bgFillStyleLst>{fills}</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>"
        ),
    );
    xml
}
