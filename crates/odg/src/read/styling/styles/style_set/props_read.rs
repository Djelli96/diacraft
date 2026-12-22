        let prefix = el.name.split_once(':').map_or("", |(prefix, _)| prefix);
        c.declare(names, &el.name, prefix);
    }
            if is_px(&prop.typed) {
                c.px.push(a.name);
            }
            // A value no cell can show is held as written, with the attributes no cell reads.
        ("links", Some(d)) => {
            let parts: Vec<&str> = a.value.split_ascii_whitespace().collect();
            if let [l, f, t] = parts.as_slice() {
                d.links = Some([(*l).to_owned(), (*f).to_owned(), (*t).to_owned()]);
            }
        }
        ("glue", Some(d)) if a.value == "own" => d.glue_own = true,
                _ => 2,
            };
            if let Some(slot) = d.group_frame.get_mut(at) {
                *slot = Some(a.value.to_owned());
            }
        }
        }
        (local, Some(d)) if crate::ext::names::owned(local) => {
            if d.tier2.len() < crate::ext::payload::MOST_ATTRIBUTES {
                d.tier2.push((local.to_owned(), a.value.to_owned()));
            } else {
