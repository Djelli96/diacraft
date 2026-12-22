        let sheet = &*n.shape.sheet;
        let Some(media) = n.shape.foreign.as_ref().and_then(|f| f.picture.as_ref()) else {
            return refuse("a new picture with no picture");
        };
        }
        if n.shape.text.as_ref().is_some_and(|t| !t.parts.is_empty()) {
        if !n.shape.children.is_empty() {
            return refuse("a new picture that is a group (a later version writes it)");
        }
        // The kind of picture by its own bytes, as the reader judges: the formats it holds (an SVG also by its given type).
        let Some(ty) = media_type_of(media) else { return refuse(WORDS_NOT_DRAWN) };
        // An SVG or a WebP picture is two images, the original and the PNG that stands for it.
        let original = diacraft_doc::standin::Original::of_media(media);
        // A turn is written as a custom shape's is (`draw:transform`), and the reader gives it back as `Angle`. A flip is `style:mirror` on the picture's own style, a vertical one with a half
        // turn more (`picture::mirrored_and_half_turned`).
            geometry: false,
            outline_sections: 1,
            picture: true,
            route: None,
            glued: [false, false],
            text: "",
            text_native: false,
            format: None,
            layer: layer_row,
            outline: None,
            object: false,
        };
        // In a turned or flipped group, the turn and flips the read gives and the model lacks are carried at 0, not said to be gone.
            (Some(book), _) => {
                // A picture of a file is written under the entry it was read from.
                };
                Some(added.to_owned())
            }
            (None, false) => return Err(WriteError::Mismatch("a new picture of a package without the book of the save's pictures")),
            (None, true) => None,
        };
        // The replacement's entry, after the original's, so that the names go in the order of the frame's images.
            (Some(png), Some(book)) => {
                let png_type = picture_type(&png.bytes).ok_or(WriteError::Unsupported(WORDS_NO_STANDIN))?;
        // The end of the `draw:image` written: the paragraphs it held, when it held any, and else none. A frame that writes no picture of its own (a carried object's replacement among
        // its kept children) has no place for them, and they are counted as left out.
            // The `xlink` prefix is declared on the element: the part's own binding is not assumed, and the declaration is never wrong where it is.
            // A picture of a file has the attributes its element had, and the replacement of an object the form of its reference LibreOffice writes.
            }
            Some(name) => format!(
                "<{0}:image xmlns:xlink=\"{XLINK_URI}\" xlink:href=\"{1}\"{2} xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"{close}",
            (None, _) => String::new(),
            (Some(_), Some(name)) => format!(
                "<{0}:image xmlns:xlink=\"{XLINK_URI}\" xlink:href=\"{1}\"{2} xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"/>",
        // The children the file kept (an object's element) come first: a consumer shows the first child it supports, and the replacement picture is the last resort. The
        // frame's own glue points come after its content (`KeptMarkup::after`).
    n: &NewShape,
    diff: &PageDiff,
    pfx: &Pfx,
    id: Option<&str>,
    z: Option<i64>,
    tc: &TierCtx<'_>,
