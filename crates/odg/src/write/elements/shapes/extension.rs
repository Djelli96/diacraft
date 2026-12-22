        let mut keys: HashSet<(&str, Option<u32>)> = HashSet::new();
        if !n.shape.sheet.sections.iter().all(|s| keys.insert((s.name.as_str(), s.ix))) {
            return refuse("a new shape with two sections of one name (the file carries a section by its name)");
        }
        let page_id = match n.at.owner {
            diacraft_doc::Owner::Page(id) => Some(id),
            _ => None,
        };
        let own = page_id.filter(|_| n.shape.children.is_empty()).map_or(&[][..], |page| markers.of(page, Some(n.shape.id)));
        let mut tier2 = native::tier2_with(&n.shape, native, tc.referenced.contains(&n.shape.id), own);
        if let Some(glue) = tc.onto.get(&n.shape.id) {
            tier2.connects.clone_from(glue);
            if tier2.id.is_none() {
                tier2.id = Some(n.shape.id);
            }
        }
            return refuse(WORDS_PIN_DISAGREES);
        }
        let mut named: Vec<u32> = Vec::new();
            for cell in section.cells.values().chain(section.rows.iter().flat_map(|r| r.cells.values())) {
                named.extend(native::formula_sheets(cell));
            }
        }
            return refuse(
                "a formula of a new shape that names a shape of the file that the save is not to give an ID (a shape that is taken away in the same save has none the formula can rely on)",
            );
        }
