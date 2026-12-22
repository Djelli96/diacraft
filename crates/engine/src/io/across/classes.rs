#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Classes(u32);

impl Classes {
    /// Puts the "document data" class in: something rides that no finer word names (the catch-all that keeps a carrier from carrying anything unnamed).
    pub(crate) fn catch_all(&mut self) {
    fn bit(class: usize) -> u32 {
        u32::try_from(class).ok().and_then(|class| 1u32.checked_shl(class)).unwrap_or(0)
    }

    /// The words, in the order of the vocabulary.
    pub(crate) fn words(self) -> Vec<String> {
        VOCABULARY.iter().enumerate().filter(|(at, _)| self.has(*at)).map(|(_, word)| (*word).to_owned()).collect()
    }

    /// Whether no class is in.
    pub(crate) fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// The class a word of the `.odg` writer's own (`diacraft_odg::SaveNote::Carried`) stands for, in the vocabulary: its "package parts" are the parts no other word names.
    })
}

/// The classes `words` name (the writer's words, made plain) among `into`.
pub(crate) fn from_writer<'a>(words: impl IntoIterator<Item = &'a str>, into: &mut Classes) {
    for word in words {
        if let Some(class) = plain(word) {
            into.add(class);
        }
    }
}

    }
    // The document's own data.
    if let Some(data) = doc.ext.get() {
        let diacraft_doc::ExtData { odf, vsdx: _, native } = data;
        let OdfDoc { kept, mimetype, roots, manifest_rows, meta, settings, definitions, layers, styles } = odf;
        walk.step(definitions.len().saturating_add(styles.len()).saturating_add(layers.len()))?;
        }
        for definition in definitions {
            walk.classes.add(match definition.family {
    }
    // The parts and the properties of the other formats.
    walk.step(doc.parts.len())?;
    for part in doc.parts.iter().filter(|p| p.format != Format::Vsdx) {
        if is_macro_part(part) || is_object_part(part) {
            // (Said by the writer: a macro project may be left out, and an object may be an embedding.)
            continue;
        }
        walk.classes.add(match part.role {
        });
    }
    if doc.props.custom.iter().any(|c| c.format != Format::Vsdx) {
    for style in doc.styles.iter() {
        walk.style(style)?;
    }
    for page in doc.pages.iter() {
        walk.page(page)?;
    }
    for master in doc.masters.iter() {
        walk.step(1)?;
        walk.shapes(&master.shapes)?;
    }
    Ok(walk.classes)
}

/// The classes the drawing adds to what the `.odg` writer says it carried: the window settings the model holds (the windows part of a VSDX file, which the document file carries).
pub(crate) fn into_odf(doc: &Document) -> Classes {
    let mut classes = Classes::default();
    if doc.vsdx.as_ref().is_some_and(|held| held.windows.is_some()) {
    }
    classes
}

/// Whether the class is the one that rides on shapes (the rest ride in DiaCraft's document data).
pub(crate) fn is_shape_class(word: &str) -> bool {
}

/// The number of digital signature parts of the format `format` that `doc` holds: the signatures of a file of that format, which no longer match the file the model writer makes.
pub(crate) fn signatures_of(doc: &Document, format: Format) -> u32 {
    let count = doc
        .parts
        .iter()
        .filter(|p| {
            p.format == format
                && match format {
                    // An `.odg`'s signature entry (`META-INF/documentsignatures.xml`): the file is one signature record. (The macros' own belongs to the macro project.)
                    Format::Odf => p.role == PartRole::Signature,
                    // A VSDX package's XML signature parts, as the writer counts them (`write/held.rs`).
                    Format::Vsdx => p.role == PartRole::Signature && p.media_type.to_ascii_lowercase().contains("xmlsignature"),
                    Format::Native => false,
                }
        })
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

#[cfg(test)]
