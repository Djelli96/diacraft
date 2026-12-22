/// The Edit Data Graphic or New Data Graphic dialog while it is open.
#[derive(Clone, Debug)]
        match &self.name {
            Some(name) => format!("Edit Data Graphic: {}", shown(name, 64)),
            None => "New Data Graphic".to_owned(),
        }
    }

    /// Why OK and Apply are quiet.
        (self.name.is_none() && self.draft.items.is_empty()).then_some("Add an item with New Item.")
    }

    /// Whether anything is changed since the dialog opened or Apply last sent it: the draft, or Only selected shapes chosen.
        !self.draft.same_content(&self.original) || self.scope == Scope::Selected
    }

    /// Whether Apply can be pressed: there is something to send, and the data graphic can be made.
        self.why().is_none() && self.changed()
    }

    /// Only selected shapes needs a shape, and a data graphic that has been made.
        self.name.is_some() && !self.shapes.is_empty()
    }

    /// Whether the row `at` holds an item that draws: a Color by Value item draws no member, and a move of one, or past one, changes nothing.
    fn draws(&self, at: usize) -> bool {
        self.draft.items.get(at).is_some_and(|i| i.kind != ItemType::ColorByValue)
    }

    /// Move Up is live on an item that draws and has another that draws above it: not on the first row, and not on a Color by Value item.
        self.row.is_some_and(|at| self.draws(at) && at.checked_sub(1).is_some_and(|above| self.draws(above)))
    }

    /// Move Down is live on an item that draws and has another that draws below it.
        self.row.is_some_and(|at| self.draws(at) && self.draws(at.saturating_add(1)))
    }

        if item.kind == ItemType::ColorByValue {
            String::new()
        } else if item.use_default_position {
            "Default".to_owned()
        } else {
            format!("{}, {}", item.position.horizontal.caption(), item.position.vertical.caption())
        }
    }

    /// Gives the items their defaults after the draft changed, and finds the row again. A new item stays where it was added, at the end, until the definition is written: the table lists a
    /// Color by Value item first only when it opens on a written definition.
        self.draft.follow_defaults();
        self.row = self.draft.items.iter().position(|i| i.same_content(item));
    }

        let Some(at) = self.row.filter(|at| *at < self.draft.items.len()) else { return };
        self.draft.items.remove(at);
        self.row = (!self.draft.items.is_empty()).then(|| at.min(self.draft.items.len().saturating_sub(1)));
        self.error = None;
    }

        let Some(at) = self.row else { return };
        let to = if up { at.checked_sub(1) } else { at.checked_add(1) };
        if let Some(to) = to
            && self.draft.move_item(at, to)
        {
            self.row = Some(to);
            self.error = None;
        }
    }

    /// The commands OK and Apply send for the draft: `(command, params)`. New Data Graphic's `give` is whether the shapes selected get the data graphic it makes.
        let items: Vec<Value> = self.draft.items.iter().map(item_params).collect();
        let position = json!({"horizontal": self.draft.default_position.horizontal.word(), "vertical": self.draft.default_position.vertical.word()});
        match &self.name {
            Some(name) => {
                let mut params = json!({
                    "name": name, "items": items, "default_position": position, "show_border": self.draft.show_border, "hides_text": self.draft.hides_text,
                });
                if let (Scope::Selected, Some(map)) = (self.scope, params.as_object_mut()) {
                    map.insert("scope".to_owned(), json!(self.scope.word()));
                    map.insert("ids".to_owned(), json!(self.shapes));
                    map.insert("page".to_owned(), json!(self.page));
                }
                vec![("data_graphic.edit", params)]
            }
            None => {
                let define = json!({
                    "name": next_name, "items": items, "default_position": position, "show_border": self.draft.show_border, "hides_text": self.draft.hides_text,
                });
                let mut out = vec![("data_graphic.define", define)];
                // The new data graphic goes to the shapes selected, where the person says so.
                if give && !self.shapes.is_empty() {
                    out.push(("data_graphic.apply", json!({"graphic": next_name, "ids": self.shapes, "page": self.page})));
                }
                out
            }
        }
    }
}

