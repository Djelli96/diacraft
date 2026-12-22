    let count = attrs.peek(Ns::Text, "c").and_then(units::integer).unwrap_or(1).clamp(1, MOST_SPACES);
    let count = usize::try_from(count).unwrap_or(1);
    r.text_units(count);
    r.take_text(count)?;
    let fixed = attrs.peek(Ns::Text, "fixed").and_then(units::boolean).unwrap_or(false);
    // The shown text is held twice, in the text and as the field's cached value: charged from its nodes' lengths before it is made.
    let formula = match kind {
        "page-number" => Some("PAGENUMBER()"),
        "page-count" => Some("PAGECOUNT()"),
        "file-name" => Some("FILENAME()"),
        _ if !fixed => Some("NOW()"),
        _ => None,
    };
            if attrs.peek(Ns::Style, "data-style-name").is_some() {
                r.keep("field_format");
            }
        }
    }
    // The field's element, over the characters it shows.
    r.keep("text_mark");
    // The mark is held whole where it stands, a zero-width part of the text (`TextPart::OdfRaw`), charged before it is made.
    // **A drawing object in a paragraph**: a frame anchored as a character (a picture, a text box, an object), a shape, a group or a hyperlink round one. It is an
    // object the text holds at a place, and none of its characters (its own paragraphs, a picture's text) are the paragraph's: it is held whole where it stands, a zero-width part of the text
    // it and its picture and its paragraph after it, inside the paragraph.
    r.keep("text_object");
    }
    // Its element, over the characters it shows, with the elements inside it as runs of their own.
