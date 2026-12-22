        if ops.is_empty() && values.iter().all(|v| v.attrs.is_empty()) {
            let kept = self.text_remainder(family, name, &[], &[])?;
        .filter(|v| {
            // The text properties of a paragraph style stand while the paragraph does: they are written as they were, and the stamp they carry tells the text that is on their row.
            if paragraph && !v.group.is_paragraph() {
                return true;
            }
            v.group.is_paragraph() == paragraph && v.stamp == Some(stamp_text_group(row, v.group))
        })
    if family == Fam::Text {
        whole.extend(["LangLatin", "LangAsian", "LangComplex"]);
    }
    if !row.cells.contains_key("DblUnderline") {
        ops.retain(|o| !(o.local == "text-underline-style" && matches!(&o.val, Val::Text(t) if t == "none")));
    }
