const WORDS_BACK_NOWHERE: &str = "a page whose BackPage names no background page (an .odg page says its background only by the master page it names)";

/// A master page element the save writes.
#[derive(Debug)]
pub(crate) struct NewMaster {
    pub name: String,
    pub display: Option<String>,
    pub layout: String,
    /// The drawing-page style it names.
    pub style: Option<String>,
    /// The place of the background page in the model whose entry this is; `None` for a copy or a master page with no shapes.
    pub page_at: Option<usize>,
    /// The shapes it holds, as new shapes: the background page's own; `None` for a master page with no shapes.
    pub contents: Option<PageDiff>,
    /// What the model keeps of the master page's other children (`.odg` data of a page read from one).
    pub kept: Vec<RawNode>,
    /// The place among the styles part's master pages it is put before; `None` at the end of the master styles.
    pub before: Option<usize>,
}

/// A page layout the save adds.
#[derive(Debug)]
pub(crate) struct NewLayout {
    pub name: String,
    pub ops: Vec<Op>,
    pub unit: LenUnit,
}

/// What DiaCraft's document file says of the master pages of the drawing as the save leaves it (item 4).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Entries {
    /// For each background page, by its place in the model: the name of its master page and of the master page of its own background page.
    pub backgrounds: HashMap<usize, (String, Option<String>)>,
    /// Each copy of a master page: its name and the name of the master page it is a copy of.
    pub copies: Vec<(String, String)>,
    /// For each page on a master page of a background page or a copy of one, by its place in the model: where the markup takes its margins and orientation from, which may not be the page's own
    /// (Q33B (b)).
    pub papers: HashMap<usize, Paper>,
}

/// Where the layout of the master page a page names has its margins and orientation from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Paper {
    /// The page of the model at this place, whose cells the layout is written from.
    Model(usize),
    /// The page of the file at this place, which names the same master page: its markup says what the layout holds.
    Held(usize),
}

    pub doc: &'a Document,
    pub diff: &'a Diff,
    pub held: &'a ShapeIndex,
    pub masters: &'a [MasterInfo],
    pub content: &'a Scan,
}

// ------------------------------------------------------------------------------------------------------------------------------ writing

/// What writing the master pages of a plan leaves: for each background page written (by its place in the model), the entry of its shapes and what the check reads back of them.
#[derive(Default)]
}

impl Editor<'_, '_> {
    /// Writes what the plan `back` says into `styles.xml`: the layouts edited and added, the master pages renamed to another layout, taken out and added.
        &mut self,
        back: &BackPlan,
        masters: &[ScanPage],
        layouts: &[LayoutDef],
    ) -> Result<Wrote, WriteError> {
        let mut wrote = Wrote::default();
        if !back.any() {
            return Ok(wrote);
        }
        let layout_at: HashMap<&str, usize> = layouts.iter().enumerate().rev().map(|(i, l)| (l.name.as_str(), i)).collect();
        for (name, ops, unit) in &back.layout_ops {
            self.work.charge_steps(1)?;
            let layout = layout_at
                .get(name.as_str())
                .and_then(|i| layouts.get(*i))
                .ok_or(WriteError::Mismatch("a layout the plan names is not in the part"))?;
            let props = layout.props.ok_or(WriteError::Unsupported("a page layout with no properties element"))?;
            let mut tag = TagEdit::untracked(self.bytes, props.open, props.scope, self.work)?;
            let mut said = Vec::new();
            let mut ctx = Ctx { scopes: &mut self.scopes, work: &mut *self.work, limits: self.limits, unit: *unit };
            ctx.write_ops(&mut tag, &mut self.splicer, ops, &mut said)?;
        }
        // After the last layout the part has (one taken out ends where the new ones begin: the edits touch and share no byte).
        let last = layouts.iter().max_by_key(|l| l.end).ok_or(WriteError::Unsupported("a part with no page layout to put a new one by"))?;
        let scope = last.props.map(|p| p.scope).ok_or(WriteError::Unsupported("a page layout with no properties element"))?;
        for new in &back.layouts {
            self.work.charge_steps(1)?;
            let pfx = Pfx::of(&mut self.scopes, scope, self.work);
            let mut said = Vec::new();
            let text = format!(
                "<{0}:page-layout {0}:name=\"{1}\"{2}><{0}:page-layout-properties{attrs}/></{0}:page-layout>",
                pfx.style,
                escape_value(&new.name, b'"'),
                pfx.declare
            );
            self.work.charge_copy(text.len(), self.limits)?;
            self.splicer.insert(last.end, text);
        }
        for (at, layout) in &back.relayout {
            let master = masters.get(*at).ok_or(WriteError::Mismatch("a master page the plan names is not in the part"))?;
            let mut tag = TagEdit::untracked(self.bytes, master.open, master.scope, self.work)?;
            self.work.charge_attribute(self.limits)?;
            match tag.find(&mut self.scopes, Ns::Style, "page-layout-name", self.work) {
                Some(found) => tag.set(&mut self.splicer, found, layout)?,
                None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Style, "page-layout-name", layout)?,
            }
        }
        let holder = master_styles.ok_or(WriteError::Unsupported("a styles.xml with no office:master-styles to put a master page in"))?;
        if holder.empty && !back.masters.is_empty() {
            return Err(WriteError::Unsupported("a styles.xml whose office:master-styles is empty"));
        }
        for new in &back.masters {
            let to = match new.before {
                Some(at) => masters.get(at).ok_or(WriteError::Mismatch("a master page the plan names is not in the part"))?.lead,
                None => holder.close_start,
            };
        for &at in &back.removed {
            let master = masters.get(at).ok_or(WriteError::Mismatch("a master page the plan takes out is not in the part"))?;
            self.splicer.remove(master.lead, master.end);
            if let Some(book) = self.book.as_mut() {
                book.unit_removed(master.lead, master.end, self.work);
            }
        }
        for name in &back.dead_layouts {
            self.work.charge_steps(1)?;
            let layout = layout_at
                .get(name.as_str())
                .and_then(|i| layouts.get(*i))
                .ok_or(WriteError::Mismatch("a layout the plan takes out is not in the part"))?;
            self.splicer.remove(layout.lead, layout.end);
        }
    }

    /// Writes the new master page `new` at `to`, in the scope of `office:master-styles`.
    fn write_master(&mut self, new: &NewMaster, to: usize, scope: u32, wrote: &mut Wrote) -> Result<(), WriteError> {
        self.work.charge_steps(1)?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let mut tag = format!("<{0}:master-page {0}:name=\"{1}\"", pfx.style, escape_value(&new.name, b'"'));
        if let Some(display) = &new.display {
            if has_bad_char(display) {
                return Err(WriteError::Unsupported(WORDS_XML_CHAR));
            }
            tag.push_str(&pfx.attr(Ns::Style, "display-name", display));
        }
        tag.push_str(&pfx.attr(Ns::Style, "page-layout-name", &new.layout));
        if let Some(style) = &new.style {
            tag.push_str(&pfx.attr(Ns::Draw, "style-name", style));
        }
        tag.push_str(&pfx.declare);
        tag.push('>');
        self.work.charge_copy(tag.len(), self.limits)?;
        self.splicer.insert(to, tag);
        // The master page has no element in the part: its shapes are put after the start tag, in the order the model has them.
        let page = ScanPage { open: (to, to), scope, ns: Some(Vec::new()), ..ScanPage::default() };
        for node in &new.kept {
            if let RawNode::Element(el) = node {
                match self.kept_element(el, &page, &pfx)? {
                    Some((text, _)) => self.splicer.insert(to, text),
                    None => self.notes.push(crate::SaveNote::DocumentDataUnwritten { definitions: 0, layers: 0, styles: 0, containers: 1 }),
                }
            }
        }
        if let Some(diff) = &new.contents {
            let held = PageShapes::new(diff.source);
            // New connectors take ids above the largest the part holds, and the next master page's go on from there.
            self.max_id = self.max_id.saturating_add(diff.new_connects.len() as u64);
            if let Some(at) = new.page_at {
                wrote.pages.push((at, done));
            }
        }
        self.splicer.insert(to, format!("</{}:master-page>", pfx.style));
        Ok(())
    }
}

/// Refuses a drawing in which a page's `BackPage` names no page, a page that is not a background page, or the page itself: such a value has no place in an `.odg`, and
/// it is not dropped without a word.
    let pages = doc.pages.len();
    work.charge_steps(pages.saturating_mul(2))?;
    let mut backgrounds = HashSet::new();
    backgrounds.try_reserve(pages).map_err(|_| WriteError::Limit { what: "memory for the pages of the drawing", max: pages as u64 })?;
    backgrounds.extend(doc.pages.iter().filter(|p| p.background).map(|p| p.id));
    for page in doc.pages.iter() {
        if page.back_page.is_some_and(|back| back == page.id || !backgrounds.contains(&back)) {
            return Err(WriteError::Unsupported(WORDS_BACK_NOWHERE));
        }
    }
    Ok(())
}

/// Plans what a save does to the master pages of a drawing with background pages ([module documentation](self)). `users` counts the pages of the file that name each master page by name, the
/// pages the save takes away already out, and is brought to what it is after the save.
    i: &Inputs<'a>,
    users: &mut HashMap<String, usize>,
    namer: &mut Names,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<BackPlan, WriteError> {
    let pages = i.doc.pages.len();
    let mut place_of = HashMap::new();
    place_of.try_reserve(pages).map_err(|_| WriteError::Limit { what: "memory for the pages of the drawing", max: pages as u64 })?;
    for (at, page) in i.doc.pages.iter().enumerate() {
        place_of.entry(page.id).or_insert(at);
    }
    let masters: &'a [MasterInfo] = i.masters;
    let mut by_name: HashMap<&'a str, usize> = HashMap::new();
    for (m, info) in masters.iter().enumerate() {
        by_name.entry(info.name.as_str()).or_insert(m);
    }
    work.charge_steps(pages.saturating_add(i.masters.len()))?;
    let taken = i.masters.iter().map(|m| m.name.clone()).collect();
    let layouts = i.masters.iter().filter_map(|m| Some((m.size.clone()?, m.layout.clone()?))).collect();
    let mut p = Planner {
        i,
        namer,
        work,
        limits,
        place_of,
        by_name,
        taken,
        removed: BTreeSet::new(),
        gone: BTreeSet::new(),
        layouts,
        names: HashMap::new(),
        copies: Vec::new(),
        blanks: Vec::new(),
        next_number: HashMap::new(),
        out: BackPlan::default(),
    };
    p.run(users)?;
    Ok(p.out)
}
