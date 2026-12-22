        let mut inline_here: HashSet<usize> = HashSet::new();
        for image in &found.images {
        // An href that names a file of the package and is no picture of an image: an object, a font, a list's bullet picture.
        let named: HashSet<String> = found.hrefs.iter().cloned().collect();
        for href in &named {
            {
                return refuse("a package part a flat document has no place for is named by an href (an embedded object, a font or another file)");
            }
        }
    let Some((href_at, entry)) = image
        .attrs
        .iter()
        .enumerate()
        .filter_map(|(k, a)| {
            let name = std::str::from_utf8(bytes.get(a.name.0..a.name.1)?).ok()?;
            (name.split_once(':').is_some_and(|(_, l)| l == "href") && !name.starts_with("xmlns")).then_some((k, a))
        })
    if folder {
        return refuse(
            "a package with an embedded object (a folder an href names): a flat document holds it as an inline document, which no rule here writes",
        );
    }
    if image.has_data {
        return refuse(WORDS_TWO_SOURCES);
    }
        return refuse("a package whose root binds no prefix to the office namespace to write an inline picture under");
    };
    // The picture: inflated only now, and charged to the bytes a save may copy; its media type from the manifest, else the signature.
    // Before the picture is inflated: what the conversion holds is estimated from the sizes the archive states, and refused past what a save may hold. Each
    // reference to a picture is a copy of it inline: the picture inflated, its characters, and the part they are spliced into, and the markup round it.
        return Err(WriteError::Limit {
            what: "bytes of memory a conversion to a flat document holds (the package's pictures, each copied inline where an image names it)",
        .and_then(|e| e.media_type.as_deref())
        .filter(|m| !m.is_empty())
        .map_or_else(|| signature_media(&data).to_owned(), str::to_owned);
    let has_mime = has_local(bytes, &image.attrs, "mime-type")?;
    let encoded = base64_lines(&data)?;
    let binary = format!("<{office}:binary-data>{encoded}</{office}:binary-data>");
    // The attribute's own text, and the white space before it, taken out.
    let mut from = attr.name.0;
    while let Some(before) = from.checked_sub(1)
        && bytes.get(before).is_some_and(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
    {
        from = before;
    }
    splicer.remove(from, attr.value.1 + 1);
    let draw_prefix = image.qname.split_once(':').map(|(p, _)| p.to_owned()).or(draw);
    // Only a `draw:image` is given its media type; a `draw:fill-image` is read by the bytes it holds.
    if !has_mime && !image.fill {
        let Some(draw_prefix) = draw_prefix else {
            return refuse("an image whose element binds no prefix to the drawing namespace to write draw:mime-type under");
        };
        let at = if image.empty { image.end.saturating_sub(2) } else { image.end.saturating_sub(1) };
        splicer.insert(at, format!(" {draw_prefix}:mime-type=\"{}\"", escape_value(&media, b'"')));
    }
    if image.empty {
        splicer.replace(image.end.saturating_sub(2), image.end, format!(">{binary}</{}>", image.qname));
    } else {
        splicer.insert(image.end, binary);
    }
        let at = index.get(name).copied().unwrap_or(usize::MAX);
        if *folder {
            if !left_out(name) {
                return refuse("a package folder a flat document has no place for (an object, or code)");
            }
            continue;
        }
        let placed = matches!(name.as_str(), "content.xml" | "styles.xml" | "meta.xml" | "settings.xml") || left_out(name) || inlined.contains(&at);
        let signature = name.strip_prefix("META-INF/").is_some_and(|rest| rest.contains("signatures"));
        if signature {
            notes.push(SaveNote::SignatureStale);
        } else if !placed && !name.starts_with("META-INF/") {
            return refuse("a package part a flat document has no place for (code, an object, or a file nothing names)");
        }
    }
