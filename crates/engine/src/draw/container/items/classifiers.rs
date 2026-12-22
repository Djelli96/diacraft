        let mut found = Classifiers { lists: Vec::new(), holder: HashMap::new() };
        for list in &page.containers {
            if page.typed(*list) != Some("List") || !is_classifier(page, *list)? {
                continue;
            }
            // Tied both ways, as the layout takes them.
            let items = list_items(page.doc, page.id, *list)?;
            for item in &items {
                found.holder.entry(*item).or_insert(*list);
            }
            found.lists.push((*list, items));
        }
        Ok(found)
    }

        self.lists.is_empty()
    }

    /// The classifier that lays `item` out.
        self.lists.iter().any(|(l, _)| *l == list)
    }

    /// The items of the classifier `list`, as the page was read.
        self.lists.iter().find(|(l, _)| *l == list).map(|(_, items)| items.as_slice())
    }

    /// Whether the classifier takes and loses no item: Lock Container, or a locked layer.
        Ok((Settings::read(page, list)?.locked, page.on_locked_layer(list)?))
    }
}

    let mut out = Unique::new();
    for id in ids {
        if page.has(*id)
            && let Some(list) = classifiers.holder_of(*id)
        {
            out.push(list);
        }
    }
    out.into_vec()
}

