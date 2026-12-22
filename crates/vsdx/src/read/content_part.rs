        let (mut shapes_seen, mut connects_seen) = (false, false);
        let (mut shapes_kept, mut connects_kept) = (Kept::default(), Kept::default());
        let mut typed = 0usize;
        for node in &root.children {
            let Node::El(child) = node else {
                self.pass_other(&mut root_kept.kept, typed, node)?;
                continue;
            };
            let csc = sc.enter(child);
            if csc.ns_of(child).is_ours() && child.is("Shapes") && !shapes_seen {
                shapes_seen = true;
                let (list, rest) = self.read_shapes(&mut ps, child, &csc, 1, None)?;
                parsed.shapes = list;
                shapes_kept = rest;
                typed += 1;
            } else if csc.ns_of(child).is_ours() && child.is("Connects") && !connects_seen {
                connects_seen = true;
                let (list, rest) = self.read_connects(child, &csc)?;
                parsed.connects = list;
                connects_kept = rest;
                typed += 1;
            } else {
                self.pass_element(&mut root_kept.kept, typed, child)?;
            }
        }
        parsed.shape_count = ps.shapes;
        parsed.markers = ps.markers;
