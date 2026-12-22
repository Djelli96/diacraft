use crate::index::{PageShapes, PageSource, ShapeIndex};
use crate::limits::Limits;
    // The two indexes are of the file: as many entries as the file has pages.
    if held.pages() != base.pages.len() || fresh.pages() != base.pages.len() {
        return Err(WriteError::Mismatch("the index does not hold the pages of the drawing"));
    }
    // The layers the model's pages have that no page of the file reads (a layer added in DiaCraft): the save declares them in the document's layer set, so that another
    // program sees them. A flat drawing carries no page's layers, and is given none.
    let key = diacraft_doc::SectionKey::new("Layer", None);
    let mut changed: Vec<&diacraft_doc::Section> = Vec::new();
    // The sections of the pages that read the document's layer set (a page of the file with no set of its own, and a page the save adds), in the model's order, each with
    // the section the page had when the drawing was read (a row is changed when it is not what the page had).
    let mut reading: Vec<(&diacraft_doc::Section, Option<&diacraft_doc::Section>)> = Vec::new();
    for (at, page) in doc.pages.iter().enumerate() {
        let Some(section) = page.sheet.section(&key) else { continue };
        let matched = diff.structure.matched.get(at).copied().flatten();
        let markup = match matched {
            Some(h) => work.file_layers.get(h).cloned().flatten(),
            None => work.new_page_layers.clone(),
        };
        if matched.is_none_or(|h| !fresh.page(h).is_some_and(|p| p.own_layers())) {
            reading.push((section, matched.and_then(|h| read_layers(base, held, h))));
        }
        // One step for each row compared; no copy is made.
        work.charge_steps(section.rows.len())?;
        if !markup.is_some_and(|m| std::sync::Arc::ptr_eq(&m, section) || *m == **section) {
            changed.push(section);
        }
    }
    if !changed.is_empty() {
        let mut declared: HashSet<String> = HashSet::new();
        // The layers the document's set declares whose flags the model changed: their `draw:display` and `draw:protected` are written, the row that changed
        // deciding. The model writer's package was made with the layer set the model asks for (`model/layer_set.rs` decided it, and no row of a drawing with no
        // file is a changed one): its splice writes none again.
        if !work.model_path {
    let blank = Page { sheet: std::sync::Arc::clone(&d.sheet), ..Page::new(d.id, &d.name) };
    let source = if d.background {
        PageSource::MasterPage(usize::MAX)
    } else {
    };
    let none = PageShapes::new(source);
    // The layers the reader gives a shape on a page the save adds are the document's, with those the save adds to it.
    let markup = work.new_page_layers.clone();
    page.held_at = None;
    let new_ids: HashSet<u32> = page.new.iter().map(|n| n.shape.id).collect();
    work: &mut WriteWork,
) -> Result<PageDiff, WriteError> {
    // The page's `ID` in the file as it was read: its comments in the baseline are on it.
    let base_page_id = b.id;
        return Err(WriteError::Mismatch("the index does not hold the pages of the drawing"));
    };
    // A page a save made or changed is compared with the model as that save had it, not with the file read again, which gives
    // back more than the save wrote of a new shape and the master page a resized page was moved to.
    let saved = held_page.saved();
        return Err(WriteError::Unsupported("a change of a page's own fields, size or layers"));
    }
    let size = page_edit(d, b, &mut work.cells_compared)?;
    if held_page.source != fresh_page.source {
        return Err(WriteError::Mismatch("the index does not say where the pages came from"));
    }
    // The index of a file holds as many shape elements, and kept ones, as reading the file again finds.
    if held_page.elements() != fresh_page.elements()
        || held_page.kept().len() != fresh_page.kept().len()
        || held_page.faces().len() != fresh_page.faces().len()
    {
        return Err(WriteError::Mismatch("the index is not the file's: it holds other shape elements than the file does"));
    }
    // A background page's size is its layout's, which the page that names its master page shares: the plan of the pages refuses an edit of it that
    // the page does not make with it (`pages::plan`).
    // The shapes of the saved page are the model's, by the `ID`s the held index knows; the file's own numbering is the same elements.
    let indexes = if saved.is_some() { (held_page, held_page) } else { (held_page, fresh_page) };
    // The layers the markup of the page gives it (its own layer set, else the document's, with those the save adds to it), which a shape's `draw:layer` is resolved against.
    let markup = work.file_layers.get(h).cloned().flatten();
        return Err(WriteError::Unsupported(WORDS_FLAT_GROUP_ID));
    }
    page.held_at = Some(h);
    page.layer_flags = own_flags;
    let new_ids: HashSet<u32> = page.new.iter().map(|n| n.shape.id).collect();
    let restructured = !page.new.is_empty() || !page.deleted.is_empty() || !page.levels.is_empty() || page.regroup.is_some();
