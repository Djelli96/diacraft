    let b: Vec<_> = base.styles.iter().map(|s| &**s).collect();
    let n: Vec<_> = doc.styles.iter().map(|s| &**s).collect();
        Some(at) => {
            if let Some(Node::El(el)) = tree.root.children.get_mut(at) {
                let esc = sc.enter(el);
                patch::patch_styles(el, &esc, &b, &n)?;
            }
        }
        None => {
            if !b.is_empty() {
                return Err(WriteError::Mismatch("the document part lacks the styles the model was read from"));
            }
            let styles: Vec<Node> = n.iter().map(|s| build::style_el(s).map(Node::El)).collect::<R<Vec<Node>>>()?;
            let mut el = build::element("StyleSheets", Vec::new(), styles);
        Some(at) => {
            if let Some(slot) = root.children.get_mut(at) {
                *slot = Node::El(made);
            }
        }
        None => {
