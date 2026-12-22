        for value in held {
            let target = if family == Fam::Paragraph && !value.group.is_paragraph() { &mut text_extra } else { &mut extra };
            for (key, text) in value.attrs.iter() {
                let Some((prefix, local)) = key.split_once(':') else { continue };
                let ns = match prefix {
                    "fo" => Ns::Fo,
                    "style" => Ns::Style,
                    _ => continue,
                };
                    continue;
                }
                // A face is named by a face the part declares: the file's own name while it does, else the declared face of the family of the text.
        let (mut carriers, mut text_carriers) = (Vec::new(), Vec::new());
        if !self.legacy {
            if family == Fam::Text {
        let kept_ops: Vec<Op> =
            ops.iter().filter(|o| !extra.iter().any(|(ns, local, _)| o.ns == *ns && o.local == local.as_str())).cloned().collect();
            Some(kept) => kept,
            None => {
                let written: Vec<(Ns, String, String)> = extra.iter().chain(text_extra.iter()).cloned().collect();
                self.text_remainder(family, source, &kept_ops, &written)?
            }
        };
