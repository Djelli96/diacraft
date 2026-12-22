    for child in tree.elements() {
        let mark = names.enter(child);
        // A flat drawing reads the first `office:body` only.
        if names.is(child, Ns::Office, "body") && flat.is_none_or(|taken| taken.is_first(Child::Body, child)) {
            r.saw_element();
            hold_attrs(r, hold, &format!("content.xml/{}", child.name), child)?;
            let path = [Link::of(tree), Link::of(child)];
            let mut read_in = 0usize;
            for body in child.elements() {
                r.saw_element();
                let b = names.enter(body);
                match names.element(body) {
                    (Ns::Office, "drawing") => {
                        hold_attrs(r, hold, &format!("content.xml/{}/{}", child.name, body.name), body)?;
                        // The declarations down to this element are the model's own (the roots); a page's own, and its shapes', are local.
                        let held = names.hold();
                        let inside = [path[0], path[1], Link::of(body)];
                        let mut read_pages = 0usize;
                        for page in body.elements() {
                            r.saw_element();
                            let p = names.enter(page);
                            if names.is(page, Ns::Draw, "page") {
                                    return Err(OdgError::Limit { kind: LimitKind::Pages, max: most as u64 });
                                }
                                read_pages += 1;
                            } else {
                                r.keep("drawing_child");
                                hold_child(r, hold, &inside, read_pages, page)?;
                            }
                            names.leave(p);
                        }
                        if held {
                            names.release();
                        }
                        read_in += 1;
                    }
                    (Ns::Office, kind @ ("presentation" | "text" | "spreadsheet" | "chart" | "image")) => {
                        return Err(OdgError::NotADrawing { media_type: format!("office:{kind}") });
                    }
                    _ => {
                        r.keep("body_child");
                        hold_child(r, hold, &path, read_in, body)?;
                    }
                }
                names.leave(b);
            }
            read_before += 1;
        } else if names.is(child, Ns::Office, "font-face-decls")
            || names.is(child, Ns::Office, "automatic-styles")
            || names.is(child, Ns::Office, "body")
        {
            // Read apart (`read_content_styles`), or a second body of a flat drawing (`flat.rs` says so).
            read_before += 1;
        } else if hold {
            // `office:scripts`, or an element of the part this reader does not know. A flat drawing's other children are its other parts', or counted by the flat reader (`flat.rs`).
            unread::child(r, &[Link::of(tree)], read_before, child)?;
        }
        names.leave(mark);
    }
