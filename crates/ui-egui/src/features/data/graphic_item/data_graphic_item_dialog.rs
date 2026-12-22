/// Counts the openings, so that each has a card of its own.
static OPENINGS: AtomicU64 = AtomicU64::new(0);

}

/// The Edit Item dialog while it is open.
#[derive(Clone, Debug)]
    /// The day it is, where the calendar starts.
    today: Date,
    /// What a range row with no fill shows, for the first, second, third and later rows: the drawing theme's fill colour mixed with white.
impl DataGraphicItemDialog {
    /// A dialog on item `held` of the definition `name`, or on a new item, opened on `page` with `shape` selected.
        name: &str,
        held: Option<(usize, Item)>,
        default: Position,
        own: Option<String>,
        fields: Arc<Vec<PageField>>,
        (page, shape): (u32, Option<u32>),
        today: Date,
    ) -> Self {
        let field = match &held {
            Some((_, item)) => item.field.clone(),
            // A new item starts on a field of the shape it was opened over, else on the page's first.
            None => own.or_else(|| fields.first().map(|f| f.label.clone())).map(|label| braced(&label)).unwrap_or_default(),
        };
        let numeric = label_in(&field).is_some_and(|label| fields.iter().any(|f| f.label == label && f.numeric));
        let kind = held.as_ref().map_or(if numeric { ItemType::DataBar } else { ItemType::Text }, |(_, item)| item.kind);
        let tag = held.as_ref().map(|(_, item)| item.tag.clone()).unwrap_or_default();
        let drafts = ItemType::ALL
            .iter()
            .map(|of| {
                let item = match &held {
                    Some((_, item)) if item.kind == *of => item.clone(),
                    _ if *of == ItemType::IconSet => offered_icon_set(&field, &tag),
                    _ => Item { position: default, tag: tag.clone(), ..Item::new(*of, &field) },
                };
                Draft { item }
            })
            .collect();
        let mut dialog = DataGraphicItemDialog {
            opening: OPENINGS.fetch_add(1, Ordering::Relaxed),
            name: name.to_owned(),
            page,
            shape,
            index: held.as_ref().map(|(at, _)| *at),
            default,
            field,
            fields,
            kind,
            drafts,
            row: None,
            editing: None,
            focus: false,
            today,
            open_fills: [None; 4],
            icons: Icons::default(),
            error: None,
            for_draft: false,
        };
        // The rows a Color by Value item holds already are shown as they are.
        if held.is_none_or(|(_, item)| item.kind != ItemType::ColorByValue) {
            dialog.fill_colours();
        }
        dialog
    }

        if self.index.is_some() { "Edit Item" } else { "New Item" }
    }

    /// Whether the dialog changes an item of the draft Edit Data Graphic holds (and not one of the drawing's definition).
    pub(crate) fn is_for_draft(&self) -> bool {
        self.for_draft
    }

        self.drafts.get_mut(place_of(self.kind)).map(|d| &mut d.item)
    }

    /// The item as OK sends it: the draft of the type shown, on the field chosen.
        let mut item = self.draft()?.item.clone();
        item.field = self.field.clone();
        Some(item)
    }

    /// The field of the page the item reads, where it reads one by its label.
    fn page_field(&self) -> Option<&PageField> {
        let label = label_in(&self.field)?;
        self.fields.iter().find(|f| f.label == label).or_else(|| self.fields.iter().find(|f| f.label.eq_ignore_ascii_case(label)))
    }

    /// The coloring methods offered: a unique value for any field, and a range for a number field, or where the item has it.
        let held = self.drafts.get(place_of(ItemType::ColorByValue)).map_or(ColoringMethod::Unique, |d| d.item.coloring);
        let numeric = self.page_field().is_some_and(|f| f.numeric);
        if numeric || held == ColoringMethod::Range { vec![ColoringMethod::Unique, ColoringMethod::Range] } else { vec![ColoringMethod::Unique] }
    }

    /// Why OK is quiet.
        self.field.trim().is_empty().then_some("Choose a data field.")
    }

    /// Gives the Color by Value draft a row for each value of the field, where it has none, and on a number field the four ranges as its other table.
    fn fill_colours(&mut self) {
        let (values, numeric) = self.page_field().map(|f| (f.values.clone(), f.numeric)).unwrap_or_default();
        let Some(draft) = self.drafts.get_mut(place_of(ItemType::ColorByValue)) else { return };
        if draft.item.assignments.is_empty() && draft.item.coloring == ColoringMethod::Unique {
            let (unique, ranges) = starting_tables(values, numeric);
            draft.item.assignments = unique;
            if draft.item.other_assignments.is_empty() {
                draft.item.other_assignments = ranges;
            }
        }
    }

    /// The item reads `field`, a label in braces or an expression.
        if field != self.field {
            self.field = field;
            self.field_changed();
        }
    }

    /// The field changed: the rows of Color by Value are the values of the field, so they are made again.
    fn field_changed(&mut self) {
        if let Some(draft) = self.drafts.get_mut(place_of(ItemType::ColorByValue)) {
            draft.item.coloring = ColoringMethod::Unique;
            draft.item.assignments.clear();
            draft.item.other_assignments.clear();
        }
        self.row = None;
        self.error = None;
        self.fill_colours();
    }

        self.commit_editing();
        self.kind = kind;
        self.row = None;
        self.error = None;
    }

        self.commit_editing();
        let kind = self.kind;
        if let Some(item) = self.item_mut() {
            item.details = details_for(kind, &item.style, style, &item.details);
            // Rules left as the set before started them give way to those of the new one.
            if kind == ItemType::IconSet && item.rules == initial_rules(&item.style) {
                item.rules = initial_rules(style);
            }
            item.style = style.to_owned();
        }
        self.error = None;
    }

        let values = self.page_field().map(|f| f.values.clone()).unwrap_or_default();
        let Some(draft) = self.drafts.get_mut(place_of(ItemType::ColorByValue)) else { return };
        if draft.item.coloring == method {
            return;
        }
        // The rows of the method left are kept as the item's other table, and the rows of the one chosen come back from it.
        std::mem::swap(&mut draft.item.assignments, &mut draft.item.other_assignments);
        draft.item.coloring = method;
        if draft.item.assignments.is_empty() {
            draft.item.assignments = match method {
                ColoringMethod::Range => range_rows(&values),
                ColoringMethod::Unique => unique_rows(values),
            };
        }
        self.row = None;
        self.error = None;
    }

    /// Insert: a blank row after the row last used, or at the end.
        let after = self.row;
        let Some(item) = self.item_mut() else { return };
        let len = item.assignments.len();
        if len >= MAX_ASSIGNMENTS {
            return;
        }
        let row = match item.coloring {
            ColoringMethod::Unique => new_row(Matches::Value(String::new()), len),
            ColoringMethod::Range => new_row(Matches::Range { from: "0".to_owned(), to: "0".to_owned() }, len),
        };
        item.assignments.insert(at, row);
        self.row = Some(at);
        self.error = None;
    }

    /// Delete: the row last used goes.
        let Some(at) = self.row else { return };
        if let Some(item) = self.item_mut()
            && at < item.assignments.len()
        {
            item.assignments.remove(at);
            self.row = None;
            self.error = None;
        }
    }

        self.item_mut()?.rules.get_mut(rule)
    }

    /// The operand `which` (0 or 1) of rule `rule`.
        let rule = self.rule_mut(rule)?;
        Some(if which == 0 { &mut rule.first } else { &mut rule.second })
    }

        let rule = self.draft()?.item.rules.get(rule)?;
        if which == 0 { rule.first.as_ref() } else { rule.second.as_ref() }
    }

    /// Keeps what was typed: an operand left blank is none.
        if let Some(Editing::Operand { rule, which, .. }) = self.editing.take()
            && let Some(operand) = self.operand_mut(rule, which)
            && operand.as_ref().is_some_and(|o| o.text.trim().is_empty())
        {
            *operand = None;
        }
    }

    /// Escape: what was there before comes back.
        match self.editing.take() {
            Some(Editing::Detail { at, before }) => {
                if let Some(detail) = self.item_mut().and_then(|i| i.details.get_mut(at)) {
                    detail.1 = before;
                }
            }
            Some(Editing::Operand { rule, which, before }) => {
                if let Some(operand) = self.operand_mut(rule, which) {
                    *operand = before;
                }
            }
            Some(Editing::OperandField { .. } | Editing::Date { .. }) | None => {}
        }
    }

    /// The route a person chose in a Value list.
        self.commit_editing();
        let before = self.operand(rule, which).cloned();
        match route {
            Route::Keep => {}
            Route::Value | Route::Expression => {
                let kind = if route == Route::Value { OperandKind::Value } else { OperandKind::Expression };
                let text = before.as_ref().filter(|o| o.kind == kind).map(|o| o.text.clone()).unwrap_or_default();
                if let Some(operand) = self.operand_mut(rule, which) {
                    *operand = Some(Operand { kind, text });
                }
                self.editing = Some(Editing::Operand { rule, which, before });
                self.focus = true;
            }
            Route::Date => {
                let held = before.filter(|o| o.kind == OperandKind::Date).and_then(|o| Date::strptime("%Y-%m-%d", &o.text).ok());
                self.editing = Some(Editing::Date { rule, which, month: held.unwrap_or(self.today).first_of_month() });
            }
            Route::Field => self.editing = Some(Editing::OperandField { rule, which }),
        }
        self.error = None;
    }
}

/// The details the style `style` starts with, in place of those of the style `before`: a value `old` holds that is not the default of `before` carries over to a detail of the same name.
fn details_for(kind: ItemType, before: &str, style: &str, old: &[(String, String)]) -> Vec<(String, String)> {
    let defaults = default_details(kind, before);
    default_details(kind, style)
        .iter()
        .map(|(name, value)| {
            let changed = |(n, v): &&(String, String)| n == name && !defaults.iter().any(|(d, was)| d == n && was == v);
            let kept = old.iter().find(changed).map(|(_, v)| v.clone());
            ((*name).to_owned(), kept.unwrap_or_else(|| (*value).to_owned()))
        })
        .collect()
}

/// A new Icon Set item as the dialog offers it: at its own position, Right and Top, with Use default position clear, and the rules its set starts with, each equals with no operand.
fn offered_icon_set(field: &str, tag: &str) -> Item {
    let mut item = Item::new(ItemType::IconSet, field);
    item.use_default_position = false;
    item.position = Position { horizontal: Horizontal::Right, vertical: Vertical::Top };
    tag.clone_into(&mut item.tag);
    item
}

