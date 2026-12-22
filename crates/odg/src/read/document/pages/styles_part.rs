    masters.holder = Some(child);
    hold_attrs(r, hold, &key, child)?;
    let path = [Link::of(tree), Link::of(child)];
    let mut read_in = 0usize;
    for item in child.elements() {
        r.saw_element();
        let m = names.enter(item);
        match names.element(item) {
            (Ns::Draw, "layer-set") if set.layers.is_none() => {
                set.layers = Some(layers::read_layer_set(r, names, item)?);
                // The document's layer set, each layer whole.
                set.doc.layer_set(r, names, item)?;
                if hold {
                    hold_layer_set(r, names, &path, item, &format!("{key}/{}", item.name))?;
                } else {
                    count_layer_set(r, names, item);
                }
                read_in += 1;
            }
            (Ns::Style, "master-page") => {
                let master = master_page(r, names, item)?;
                // A master page that holds no shape is kept whole, its attributes and children, whether or not a page is on it: a copy writes each, and one no page
                }
                masters.list.push(master);
                read_in += 1;
            }
            _ => {
                r.keep("master_styles_child");
