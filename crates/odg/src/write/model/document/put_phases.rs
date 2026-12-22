            if definition.family == DefFamily::FillImage {
                // With its picture's entry.
        .iter()
        .filter_map(|p| p.ext.get().and_then(|d| named_by(&d.odf.master_page_attrs)))
    {
        let defined: HashSet<String> = styles
            .children
            .iter()
            .filter_map(|n| match n {
            if let Some(attributes) = key.attributes() {
                let attrs = attributes.into_iter().map(|(name, value)| (format!("draw:{name}"), value)).collect();
                styles.children.push(Node::El(El { name: "draw:stroke-dash".to_owned(), attrs, children: Vec::new() }));
            }
        }
    }
        {
            // The layout the package was made with goes when the model holds layouts of its own (the kept styles above put them in).
            if own {
                // The kept layouts were pushed last: the layouts the package made are the ones before them.
                let mut drop = total.saturating_sub(kept);
                auto.children.retain(|n| {
