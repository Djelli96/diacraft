            // **A weight, a slant or a variant that ODF 1.4 lists no value for** (a file of ODF 1.0 or 1.1 takes any text there) is written as the value it lists nearest, and the
            // value it had rides in DiaCraft's own attribute on the same element (`ext::odf14::form_14`), as `text:enable-numbering` does below; a read gives it back
            // while the attribute beside it is the one written. A part of ODF 1.0 or 1.1 takes any text and is written as it was.
            let space = if ns == Ns::Fo { crate::ext::odf14::Space::Fo } else { crate::ext::odf14::Space::Style };
                .then(|| crate::ext::odf14::listed(space, local))
                .flatten()
                .and_then(|(kind, carrier)| crate::ext::odf14::form_14(kind, text).map(|form| (form, carrier)));
            match form {
                        prefix: crate::ext::names::PREFIX.to_owned(),
                        uri: diacraft_doc::DIACRAFT_URN.to_owned(),
                        local: carrier.to_owned(),
                        value: text.to_owned(),
                    });
                }
                // A carrier of the name is written already: this value is written as it is nearest, and counted as one that was not carried.
                Some((form, _)) => {
        match crate::ext::odf14::carrier_on_properties(local_name, uri, local) {
            Some(carrier) => {
                        prefix: crate::ext::names::PREFIX.to_owned(),
                        uri: diacraft_doc::DIACRAFT_URN.to_owned(),
                        local: carrier.to_owned(),
                        value: text.to_owned(),
                    });
                }
            }
    let mut own = Bindings::new();
    declare_into(&mut own, attrs.iter());
    own
    for slot in [FontSlot::Latin, FontSlot::Asian, FontSlot::Complex] {
        let triplet = crate::lang::attributes(slot);
        if triplet.iter().any(|attribute| written.contains(attribute)) {
            written.extend(triplet);
        }
    }
    let mut seen_same: HashSet<(Ns, String)> = HashSet::new();
    let mut seen_other: HashSet<(Ns, String)> = HashSet::new();
    let mut foreign_same: HashSet<(String, String)> = HashSet::new();
    let mut foreign_other: HashSet<(String, String)> = HashSet::new();
    for child in &el.children {
        let RawNode::Element(props) = child else { continue };
        let local_name = props.name.rsplit(':').next().unwrap_or_default();
        let is_main = local_name == main;
        if !is_main && !(family == Fam::Paragraph && local_name == "text-properties") {
            continue;
        }
        let (target, seen, foreign_target, foreign_seen) = if is_main {
            (&mut out.same, &mut seen_same, &mut out.same_foreign, &mut foreign_same)
        } else {
            (&mut out.other, &mut seen_other, &mut out.other_foreign, &mut foreign_other)
        };
        for (key, text) in props.attrs.iter() {
            if declared_by(key).is_some() {
                continue;
            }
                continue;
            }
            let (prefix, local) = key.split_once(':').unwrap_or(("", key));
            // An attribute with no prefix is in no namespace, and needs no declaration.
            let uri = if prefix.is_empty() {
                Some("")
            } else {
                own.get(prefix).or_else(|| style_own.get(prefix)).or_else(|| root.get(prefix)).map(String::as_str).filter(|uri| !uri.is_empty())
            };
            let ns = match uri {
                // **An attribute of the standard's own that the schema of the version written has no place for there** (a file of ODF 1.0 or 1.1 takes any): not written as it stands. One that an earlier
                // version had and no later has rides in DiaCraft's own attribute on the same element (`diacraft:older-...`, as a style sheet's rides in the document file), and
                // is neither counted nor said; any other is left out and counted. (A part of ODF 1.0 or 1.1 takes any attribute there and would be written as it was; the model writer, the only writer
                // of a style's remainder, labels every part 1.4, so the guard is the rule for a part nothing writes today.)
