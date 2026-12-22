    /// The graphic of each shape of the page that shows one.
    shows: HashMap<u32, Give>,
    /// The shapes linked to each row of the set, as `(page, shape)`.
    by_row: HashMap<u32, Vec<(u32, u32)>>,
    /// Where each of the shapes in `shows` is: the order of the paths is the order of the shapes on the page.
    places: Named,
}

impl Donors {
    /// What `graphics`, the design graphics of page `page`, and the data graphics of the drawing on it show, and what `set` links.
        let mut shows: HashMap<u32, Give> = HashMap::new();
        for g in graphics {
            let (Some(host), Some(design)) = (g.shape, data_graphic::design(&g.design)) else { continue };
            // The range a design that draws a number draws, in the field's unit, as `data_graphic.list` gives it.
            let range = g.min.zip(g.max).filter(|_| design.follows == Some(data_graphic::Follows::Number));
            shows.entry(host).or_insert(Give::Design { design, field: g.field.clone(), range });
        }
        for host in data_graphic::definition::hosts_on(doc, page, None)? {
            if !host.definition.is_empty() {
                shows.entry(host.shape).or_insert(Give::Definition(host.definition));
            }
        }
        let places = Named::of(doc, page, shows.keys().copied())?;
        Ok(Donors { shows, by_row: set.shapes_by_row(), places })
    }

    /// The graphic of the first shape of page `page`, in page order, that is linked to the row `shape` is linked to and shows a graphic that a shape with the rows `rows` can be given
        let row = set.row_of_shape(page, shape)?;
        let mut found: Vec<(&[u32], &Give)> = self
            .by_row
            .get(&row)?
            .iter()
            .filter(|&&(on, other)| on == page && other != shape)
            .filter_map(|&(_, other)| Some((self.places.get(other)?.path.as_slice(), self.shows.get(&other)?)))
            .collect();
        found.sort_by_key(|&(path, _)| path);
        found.into_iter().map(|(_, give)| give).find(|give| give.fits(rows)).cloned()
    }
}

