
/// The most bytes of DiaCraft's extension a save writes: it is cells in attribute values, and the reader's cap on one attribute is 1 MiB.
const MOST_EXTENSION_BYTES: usize = 16 * 1024 * 1024;

/// The deepest an element of the extension is written: the container's depth cap, which the reader refuses past.
const MOST_EXTENSION_DEPTH: usize = 200;

/// What the words of a refusal call the one part a flat document is.
const THE_DOCUMENT: &str = "the document";

/// The words of a refusal of a change of the master pages of a flat drawing's background pages.
const WORDS_FLAT_BACKGROUND: &str = "a change of a background page, or of a page that names one, that changes the master pages of a flat drawing (a package is saved with such a change)";

/// What the last pass writes: the generator, the root's media type and DiaCraft's extension.
#[derive(Default)]
struct Housekeeping<'a> {
    /// DiaCraft's generator in `office:meta`: an edited save writes it, an unedited one does not.
    generator: bool,
    /// The time of the save, written as `dc:date` beside the generator (`WriteOptions::modified`).
    modified: Option<&'a str>,
    /// The kind asked for, when the root does not say it.
    media: Option<Variant>,
    /// What the root says now, which [`Head`] found in the document as it was given: where its start tag and its `office:mimetype` value lie, and the
    /// namespaces it declares.
    head: Option<&'a Head>,
    /// DiaCraft's extension as the model has it, written when `write_extension` says it differs from the document's.
    extension: Option<&'a RawElement>,
    write_extension: bool,
}

/// The fingerprint of a flat document for the index a save makes: the whole document is the one part, so it takes the content's place.
fn flat_fingerprint(bytes: &[u8]) -> Fingerprint {
    Fingerprint { content: shape::fingerprint(bytes), styles: (0, 0) }
}

/// The element `root` as XML text, written as it is held: its name, each attribute in order (the `xmlns` declarations among them), and each child in order
/// (elements, text, comments and instructions). Nothing is added: what a read of the text gives is `root` again. An element past
/// [`MOST_EXTENSION_DEPTH`] levels deep, a name that is no name, a character XML does not allow, or text past [`MOST_EXTENSION_BYTES`] is refused in words.
fn element_text(root: &RawElement, work: &mut WriteWork, limits: &Limits) -> Result<String, WriteError> {
        }
        // Held to its bytes as it grows, and at the end: the last step is checked like the others.
            return Err(WriteError::Limit { what: "bytes of DiaCraft's extension", max: MOST_EXTENSION_BYTES as u64 });
        }
    }
fn housekeeping(bytes: &[u8], wants: &Housekeeping<'_>, limits: &Limits, work: &mut WriteWork) -> Result<Option<Vec<u8>>, WriteError> {
    if !wants.generator && wants.modified.is_none() && wants.media.is_none() && !wants.write_extension {
        return Ok(None);
    }
    let words = "a change to a flat document that cannot be scanned (it is written in UTF-16, or its XML is not well-formed)";
    let FlatPlan { mut splicer, root_open_end, root_close_start, root_bound, extension } =
        meta::plan_flat(bytes, wants.generator, wants.modified, limits, work)?.ok_or(WriteError::Unsupported(words))?;
    // The kind asked for, on the root's `office:mimetype`: its value replaced where it lies, or the attribute added to the root's start tag.
    if let Some(variant) = wants.media {
        let media = escape_value(variant.media_type(), b'"');
        let head =
            wants.head.ok_or(WriteError::MediaType("the document's root cannot be read within its first 64 KiB, so the kind cannot be stated"))?;
        work.charge_attribute(limits)?;
        match head.mimetype {
            Some((from, to)) => splicer.replace(from, to, media),
            None => {
                let prefix = match head.prefix() {
                    "" => head.attr_prefix.clone(),
                    own => Some(own.to_owned()),
                }
                .ok_or(WriteError::MediaType("the document's root binds no prefix to the office namespace to write office:mimetype under"))?;
                splicer.insert(head.tag.1.saturating_sub(1), format!(" {prefix}:mimetype=\"{media}\""));
            }
        }
    }
    // DiaCraft's extension: replaced where the document has it, put last when it has none, taken out when the model has none.
    if wants.write_extension {
        let (name, text) = match wants.extension {
            Some(el) => (Some(&*el.name), Some(element_text(el, work, limits)?)),
            None => (None, None),
        };
        match (extension, text) {
            (Some((_, start, end)), Some(text)) => splicer.replace(start, end, text),
            (Some((lead, _, end)), None) => splicer.remove(lead, end),
            (None, Some(text)) => {
                // After the document's last child, on a line of its own when the document is laid out in lines.
                let lines = bytes.get(root_close_start.saturating_sub(1)) == Some(&b'\n');
                splicer.insert(root_close_start, if lines { format!(" {text}\n") } else { text });
            }
            (None, None) => {}
        }
        // The element's own prefix must be bound where it is written: on itself, or on the root, which gets the declaration when it has none.
        if let (Some(name), Some(el)) = (name, wants.extension)
            && let Some((prefix, _)) = name.split_once(':')
        {
            let declared = el.attrs.get(&format!("xmlns:{prefix}")).is_some();
            let on_root = wants.head.and_then(|h| h.declarations.iter().find(|(p, _)| p == prefix)).map(|(_, uri)| uri.as_str());
            let known = root_bound.contains(prefix);
            if !declared && !known {
                work.charge_attribute(limits)?;
                splicer.insert(root_open_end.saturating_sub(1), format!(" xmlns:{prefix}=\"{}\"", diacraft_doc::DIACRAFT_URN));
            } else if !declared && on_root.is_some_and(|uri| uri != diacraft_doc::DIACRAFT_URN) {
                return Err(WriteError::Unsupported("DiaCraft's extension in a prefix that the document's root binds to another namespace"));
            }
        }
    }
    Ok(Some(splicer.apply(work, limits)?))
}

/// The kind a save writes, and why: what the root says, and what [`WriteOptions::variant`] asks for. `None` when nothing is written of the kind (nothing was
/// asked, or the root already says what was asked).
fn media_to_write(head: Option<&Head>, asked: Option<Variant>) -> Result<Option<Variant>, WriteError> {
    let Some(variant) = asked else { return Ok(None) };
    let Some(head) = head else {
        return Err(WriteError::MediaType("the document's root cannot be read within its first 64 KiB, so the kind cannot be stated"));
    };
    let says = match &head.claim {
        Claim::Drawing => Some(Variant::Drawing),
        Claim::Template => Some(Variant::Template),
        _ => None,
    };
    Ok((says != Some(variant)).then_some(variant))
}

/// Checks the document a save made: it says the kind that was asked for on its root (so that a program that tells it by its first bytes tells the same kind).
fn check_media(bytes: &[u8], asked: Variant) -> Result<(), WriteError> {
    match shape::head(bytes).map(|h| h.claim) {
        Some(Claim::Drawing) if asked == Variant::Drawing => Ok(()),
        Some(Claim::Template) if asked == Variant::Template => Ok(()),
        _ => Err(WriteError::SelfCheck("the document made does not state the media type that was asked for, on its root".to_owned())),
    }
}

/// A copy of the document's bytes: the memory for it is asked for first, an error and not an abort when it is not had.
fn copy_of(bytes: &[u8]) -> Result<Vec<u8>, WriteError> {
    let mut copy = Vec::new();
    copy.try_reserve_exact(bytes.len()).map_err(|_| WriteError::Limit { what: "memory for the document", max: bytes.len() as u64 })?;
    copy.extend_from_slice(bytes);
    Ok(copy)
}

/// Saves `doc`, read from `original`, with `options`, as a flat document: the original is one, or a package, whose parts become the
    if Form::of(original.bytes) == Form::Package {
        let limits = &options.limits;
        let mut opened = crate::package::open(original.bytes, limits, &mut work.package).map_err(WriteError::Original)?;
            return Err(WriteError::Mismatch(
                "the index is the one a save made for other bytes than these: a save's index goes with the package that save gave",
            ));
        }
        drop(opened);
        // The document the parts were put together as: each prefix of the root's declarations once, which a flat document is.
        // The package's index is the flat document's: the elements are the same, in the same order. It goes with the bytes made.
        let index = original.index.clone().with_fingerprint(flat_fingerprint(&converted));
        let mut done = write_flat(doc, &OriginalPackage { bytes: &converted, index: &index }, options, work)?;
        done.notes.splice(0..0, notes);
        return Ok(done);
    }
    write_flat(doc, original, options, work)
}

fn write_flat(doc: &Document, original: &OriginalPackage<'_>, options: &WriteOptions, work: &mut WriteWork) -> Result<Written, WriteError> {
    let limits = &options.limits;
    if options.form == Some(Form::Package) {
        return Err(WriteError::Unsupported(
            "a flat drawing saved as a package (the pictures would move to Pictures/ and the automatic styles split by the part that uses them: no rule says which)",
        ));
    }
    let bytes = original.bytes;
    let head = shape::head(bytes);
    if !diff.any() && !extension_changed {
        // The document as given, and only the root's media type changed when a kind was asked for: the model is not edited either way.
        // An unedited Save As writes the save's time all the same.
        let modified = options.modified.as_deref().filter(|_| options.save_as);
        let wants = Housekeeping { media, modified, head: head.as_ref(), ..Housekeeping::default() };
        let (out, index) = match housekeeping(bytes, &wants, limits, work)? {
            Some(made) => {
                if let Some(variant) = media {
                    check_media(&made, variant)?;
                }
                let index = if original.index.fingerprint().is_some() {
                    original.index.clone().with_fingerprint(flat_fingerprint(&made))
                } else {
                    original.index.clone()
                };
                (made, index)
            }
            None => (copy_of(bytes)?, original.index.clone()),
        };
        return Ok(Written { bytes: out, index, notes: copies, edited: false, work: work.clone() });
    }
    let version = report.office_version.clone();
    drop(report);
    let mut cost = cost;
    cost.items = cost.items.saturating_add(grown / ITEM_BYTES);
    cost.figures = figures;
    let saving = Saving { doc, diff: &diff, options, version: version.as_deref(), cost, retype: None, copies };
    edited(bytes, original, saving, media, head.as_ref(), extension_changed, work)
}

    original: &OriginalPackage<'_>,
    saving: Saving<'_>,
    media: Option<Variant>,
    head: Option<&Head>,
    extension_changed: bool,
    work: &mut WriteWork,
) -> Result<Written, WriteError> {
    let Saving { doc, diff, options, cost, copies, .. } = saving;
    let limits = &options.limits;
    let mut notes = copies;
    let modified = options.modified.as_deref();
    let wants = Housekeeping { generator: true, modified, media, head, extension: doc.diacraft.as_deref(), write_extension: extension_changed };
    if let Some(made) = housekeeping(&current, &wants, limits, work)? {
        current = Cow::Owned(made);
    }
    let bytes: Vec<u8> = current.into_owned();
    if let Some(variant) = media {
        check_media(&bytes, variant)?;
    }
    let fingerprint = flat_fingerprint(&bytes);
        index = index.with_fingerprint(flat_fingerprint(&stamped));
        stamped
    } else {
        bytes
    };
    let held: usize = outs.iter().map(|(_, out)| out.edited.len()).sum();
    tags.try_reserve_exact(held).map_err(|_| WriteError::Limit { what: "memory for the attributes written", max: held as u64 })?;
    for (_, out) in outs.iter_mut() {
        tags.append(&mut out.edited);
    }
    if extension_changed {
        check_extension(&bytes, doc.diacraft.as_deref(), limits, work)?;
    }
    Ok(Written { bytes, index, notes, edited: true, work: work.clone() })
}

/// The document with an empty `office:styles` where R30 puts it (before `office:automatic-styles`, else `office:master-styles`, else `office:body`) when it has
/// none: the place the second pass puts the markers of line ends in (a child the save needs and the file lacks is inserted at its place). A document that has
/// the element is given back as it is.
fn ensure_styles<'a>(bytes: Cow<'a, [u8]>, limits: &Limits, work: &mut WriteWork) -> Result<Cow<'a, [u8]>, WriteError> {
    if scan.common.is_some() {
        return Ok(bytes);
    }
    let anchor = [shape::Child::AutomaticStyles, shape::Child::MasterStyles, shape::Child::Body]
        .iter()
        .filter_map(|c| scan.children.get(c.rank()).and_then(Option::as_ref))
        .min_by_key(|c| c.start)
        .ok_or(WriteError::Unsupported("a flat document with no office:styles and no place to put one"))?;
    if anchor.declares {
        return Err(WriteError::Unsupported("a flat document with no office:styles whose next child declares a namespace of its own"));
    }
    let name = match anchor.qname.split_once(':') {
        Some((prefix, _)) => format!("{prefix}:styles"),
        None => "styles".to_owned(),
    };
    splicer.insert(anchor.start, format!("<{name}/>"));
    Ok(Cow::Owned(splicer.apply(work, limits)?))
}

/// Checks that the document made holds DiaCraft's extension as the model has it: the element the scan finds first in DiaCraft's namespace is the one text the
/// model writes as, or there is none when the model has none.
fn check_extension(bytes: &[u8], wanted: Option<&RawElement>, limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let plan = meta::plan_flat(bytes, false, None, limits, work)?.ok_or_else(|| failed("the document made does not scan"))?;
    match (plan.extension, wanted) {
        (None, None) => Ok(()),
        (Some((_, start, end)), Some(el)) => {
            let text = element_text(el, work, limits)?;
            if bytes.get(start..end) == Some(text.as_bytes()) {
                Ok(())
            } else {
                Err(failed("DiaCraft's extension is not in the document made as the model has it"))
            }
        }
        (None, Some(_)) => Err(failed("DiaCraft's extension was not written")),
        (Some(_), None) => Err(failed("DiaCraft's extension was not taken out")),
    }
}

#[cfg(test)]
