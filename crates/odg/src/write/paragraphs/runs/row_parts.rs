        Some(v) => v.number.filter(|x| x.is_finite()).map(Some).ok_or(WORDS_VALUE),
        None => Ok(None),
    }
    let on = |bit: u32| bits & bit != 0;
    // The underline (bit 4) is the underline's group, so that a bold or an italic edit leaves a held underline as it is.
    let ops = vec![
        text(2, Ns::Fo, "font-weight", if on(1) { "bold" } else { "normal" }),
        text(2, Ns::Fo, "font-style", if on(2) { "italic" } else { "normal" }),
        text(2, Ns::Fo, "font-variant", if on(8) { "small-caps" } else { "normal" }),
        text(2, Ns::Style, "font-weight-complex", if on(16) { "bold" } else { "normal" }),
        text(2, Ns::Style, "font-style-complex", if on(32) { "italic" } else { "normal" }),
    ];
        Some(0.0) => "none",
        Some(1.0) => "uppercase",
        Some(2.0) => "capitalize",
        _ => return Err(WORDS_VALUE),
    };
        Some(0.0) => "0%",
        Some(1.0) => "super",
        Some(2.0) => "sub",
        _ => return Err(WORDS_VALUE),
    };
    let t = v.text.as_str();
    // An index of the fixed palette or the document's table is written as the colour it names.
    let hex = if is_colour(t) { Some(t.to_owned()) } else { named() };
    // What the palette names is held to the schema's form too (`#rrggbb`): a colour with no hash is no colour in the file.
    let Some(hex) = hex.filter(|h| is_colour(h)) else {
        return Err("a run's colour that is neither #rrggbb nor an index of the palette the document holds");
    };
        "Font" => ("Font", "font-name"),
        "AsianFont" => ("AsianFont", "font-name-asian"),
        _ => ("ComplexScriptFont", "font-name-complex"),
    };
    // A number is a place in the document's table of faces, as the engine copies the default one into the rows it makes (0: the document's own
    // font, which a text style names no face for); a place past it has no table in an `.odg` to be looked up in.
    let mut group = part(id, sig_of(v), Vec::new());
        Some(0.0) => {}
        Some(_) => return Err(WORDS_FONT_PLACE),
        None => group.faces.push((local, v.text.clone())),
    }
    // A language the file cannot say (a number of the legacy XML, a text that is no tag) is a value its attribute cannot hold.
    let said = lang::said(&v.text).ok_or(WORDS_VALUE)?;
        "DblUnderline" | "Strikethru" | "DoubleStrikethrough" | "Overline" => {
            if !n.is_some_and(|x| x == 0.0 || x == 1.0) {
                return Err(WORDS_VALUE);
            }
        // A share of the size, -1: what a run holds when nothing gives it a size for complex scripts, which the root style of a new drawing states and a row copied from it holds. An
        // OpenDocument style has no attribute for it and needs none at that value; another value is a change the file cannot say.
        let n = v.number;
        match *name {
            "HorzAlign" => {
                // In a paragraph with `Flags` 1 the alignment is said by `start` and `end`, which follow the writing direction, so that a consumer of ODF puts the text where DiaCraft
                // draws it; in any other it is `left` and `right`.
                let (align, last) = match n {
                    Some(0.0) => (if rtl { "start" } else { "left" }, false),
                    Some(1.0) => ("center", false),
                    Some(2.0) => (if rtl { "end" } else { "right" }, false),
                    Some(3.0) => ("justify", false),
                    Some(4.0) => ("justify", true),
                    _ => return Err(WORDS_VALUE),
                };
                let mut ops = vec![text(1, Ns::Fo, "text-align", align)];
                if last {
                    ops.push(text(1, Ns::Fo, "text-align-last", "justify"));
                }
                // The alignment is fed by `HorzAlign` and by `Flags` (`start` and `end` are said in a right-to-left paragraph), so either cell writes it again.
            }
            "Flags" => match n {
                Some(0.0) => parts.push(part("Flags", sig_of(v), vec![text(1, Ns::Style, "writing-mode", "lr-tb")])),
                Some(1.0) => parts.push(part("Flags", sig_of(v), vec![text(1, Ns::Style, "writing-mode", "rl-tb")])),
                _ => return Err(WORDS_VALUE),
            },
            "IndLeft" | "IndRight" | "IndFirst" | "SpBefore" | "SpAfter" => {
                let (id, local) = match *name {
                    "IndLeft" => ("IndLeft", "margin-left"),
                    "IndRight" => ("IndRight", "margin-right"),
                    "IndFirst" => ("IndFirst", "text-indent"),
                    "SpBefore" => ("SpBefore", "margin-top"),
                    _ => ("SpAfter", "margin-bottom"),
                };
                parts.push(part(id, sig_of(v), vec![op(1, Ns::Fo, local, Val::Length(n.filter(|x| x.is_finite()).ok_or(WORDS_VALUE)?))]));
            }
            "SpLine" => {
                let v_line = n.filter(|x| x.is_finite()).ok_or(WORDS_VALUE)?;
                let write = if v_line < 0.0 {
                    let percent = ((-v_line) * 100.0 * 1e9).round() / 1e9;
                    text(1, Ns::Fo, "line-height", &format!("{percent}%"))
                } else if v_line == 0.0 {
                    text(1, Ns::Fo, "line-height", "normal")
                } else {
                    op(1, Ns::Fo, "line-height", Val::Length(v_line))
                };
                parts.push(part("SpLine", sig_of(v), vec![write]));
            }
            "Bullet" | "BulletStr" | "BulletFont" | "BulletFontSize" => {}
            _ => return Err(WORDS_PARAGRAPH_CELL),
        }
    }
    if style_bits.is_some() || flag("DblUnderline").is_some() {
        let double = flag("DblUnderline").unwrap_or(false);
        let single = style_bits.is_some_and(|b| b & 4 != 0);
        let ops = if double {
            vec![text(2, Ns::Style, "text-underline-style", "solid"), text(2, Ns::Style, "text-underline-type", "double")]
        } else if single {
            vec![text(2, Ns::Style, "text-underline-style", "solid"), text(2, Ns::Style, "text-underline-type", "single")]
        } else {
            vec![text(2, Ns::Style, "text-underline-style", "none")]
        };
        // Its cells are the underline's bit of `Style` and `DblUnderline`: a bold edit leaves a held wave underline as the file has it.
        let bit = style_bits.map_or(String::new(), |b| (b & 4).to_string());
    }
    if flag("Strikethru").is_some() || flag("DoubleStrikethrough").is_some() {
        let ops = if flag("DoubleStrikethrough").unwrap_or(false) {
            vec![text(2, Ns::Style, "text-line-through-style", "solid"), text(2, Ns::Style, "text-line-through-type", "double")]
        } else if flag("Strikethru").unwrap_or(false) {
            vec![text(2, Ns::Style, "text-line-through-style", "solid"), text(2, Ns::Style, "text-line-through-type", "single")]
        } else {
            vec![text(2, Ns::Style, "text-line-through-style", "none")]
        };
        parts.push(part("Strike", sig2("Strikethru", "DoubleStrikethrough"), ops));
    }
    if let Some(on) = flag("Overline") {
        parts.push(part(
            "Overline",
            vec![text(2, Ns::Style, "text-overline-style", if on { "solid" } else { "none" })],
        ));
    }
