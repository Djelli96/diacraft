}

impl Listing {
    /// The field compared as `key`, made when it is new.
    fn tally(&mut self, key: &str, column_number: bool) -> usize {
        if let Some(at) = self.places.get(key) {
            if let Some(tally) = self.tallies.get_mut(*at) {
                tally.column_number &= column_number;
            }
            return *at;
        }
        self.places.insert(key.to_owned(), self.tallies.len());
        self.tallies.push(Tally { number: true, column_number, holders: 0, reached: 0, with: 0, item: None });
        self.tallies.len() - 1
    }

    /// A node for a data set, with its columns.
        let mut entries = Vec::new();
        for column in listed_columns(set) {
            let key = key_of(&column.display_name);
            self.named.insert(key.clone());
            if self.rows >= MAX_PAGE_FIELDS {
                self.columns_left_out += 1;
                continue;
            }
            self.rows += 1;
            let at = self.tally(&key, numbers(column.kind));
            entries.push((column.display_name.to_string(), at));
        }
        self.nodes.push(Listed { source: Source::DataSet(set.id()), title: set.name().to_owned(), entries });
    }

    /// The field a shape holds, in the row of Shape Data it makes when no data set names it. `None` for a field past the limit.
        let at = match self.places.get(&field.key).copied() {
            Some(at) => at,
            None if self.named.contains(&field.key) => return None,
            None if self.rows >= MAX_PAGE_FIELDS => {
                self.fields_left_out.insert(field.key.clone());
                return None;
            }
            None => {
                self.rows += 1;
                let at = self.tally(&field.key, true);
                if !matches!(self.nodes.last(), Some(Listed { source: Source::ShapeData, .. })) {
                    self.nodes.push(Listed { source: Source::ShapeData, title: SHAPE_DATA.to_owned(), entries: Vec::new() });
                }
                if let Some(node) = self.nodes.last_mut() {
                    node.entries.push((field.label.clone(), at));
                }
                at
            }
        };
        self.tallies.get_mut(at)
    }
}

