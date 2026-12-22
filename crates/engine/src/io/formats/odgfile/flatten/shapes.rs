    // The walk for the hidden texts and the groups' side ids has an allowance of its own (the flattening's cap, from none): its steps are no part of the flattening's count, which a drawing with nothing
    // new is held to (two steps for each shape).
    flat.hidden_text = Arc::new(walked.hidden);
    flat.group_sides = Arc::new(walked.sides);
    // The `Theme` style, which a shape that follows it keeps the links to: the root is no style a shape follows.
    let theme = crate::theme::theme_style_id(doc).filter(|id| *id != 0);
    let from_vsdx = doc.vsdx.as_ref().is_some_and(|held| !held.rels.is_empty());
    // Which shapes: by place on the page, one walk of each page's top level, a look in two maps for each. A shape that is not flattened is looked at for
    // the colours a person chose, which are `RGB(r,g,b)` in the model and constants in a file (`constants`).
    // By page: the places of the top-level shapes the copy makes, each with whether it is a group of the file walked for the members the save flattens.
        // `DrawingSizeType` (1 for a preset size, 3 for a custom one) is the engine's own mark of how a page was sized: no attribute of an `.odg` holds it, the reader makes
        // none, and the size it classifies is written as the page's size. **The model writer carries it, and so does a save into a package** (a page cell with no attribute goes
        // into DiaCraft's own document file, `model_kinds::a_page_cell_no_attribute_of_the_file_holds_survives_a_model_save`); a **flat** drawing has no document file, and its writer
        let (selection, themed_page) = (selected.numbers(), selected.is_themed());
        let (mut here, mut given, mut swapped): (Vec<(usize, bool)>, Placed, Placed) = (Vec::new(), Vec::new(), Vec::new());
        for (pos, shape) in page.shapes.iter().enumerate() {
            flat.visited = flat.visited.saturating_add(1);
            work.tick(1)?;
        let master_same = match (&made.master, current_master) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        };
        if same && let Some(style) = made.style {
            work.tick(1)?;
            let at = SheetRef::Shape(ShapeRef::top(
                u32::try_from(pos).map_err(|_| "a page has too many shapes".to_owned())?,
            ));
        new = one.restated(new.as_ref().unwrap_or(shape), &at, work)?.or(new);
    }
    // Every master the model holds is the copy's too, the file's own and the ones a drop brought: the writer writes them into DiaCraft's
    // document file, and the copies of the shapes made from them keep their links, so that a file read again has the shape linked to its master.
        flat.steps = work.steps;
        flat.replaced = work.replaced;
        if let Some(mut counted) = out.counted_mut(&SheetRef::Page(page.id)) {
            counted.remove_cell(&CellAddr::direct("DrawingSizeType"));
        }
    }
        if let Some(target) = page_mut(&mut out, page.id) {
            for (pos, shape) in swapped {
                if let Some(slot) = target.shapes.get_mut(pos) {
                    *slot = shape;
                }
            }
        }
    }
    // The style sheets by `ID`, for the text a shape reaches through its `TextStyle` link (`Flattener::text_style_loss`): a table made once, and only when a
    // shape is flattened (a drawing that flattens nothing pays nothing for it), charged a step for each sheet before it is made.
    let mut styles: HashMap<u32, &Arc<Style>> = HashMap::new();
        styles.try_reserve(doc.styles.len()).map_err(|_| starved())?;
        work.tick(doc.styles.len() as u64)?;
        styles.extend(doc.styles.iter().map(|s| (s.id, s)));
    }
    // What is newly not carried, by kind: how many shapes, and the first.
    let mut dropped: HashMap<Lost, (u64, (u32, u32))> = HashMap::new();
    for (at, positions) in picks {
        let (selection, themed_page) = (selected.numbers(), selected.is_themed());
        let glued: HashSet<u32> = page.connects.iter().map(|c| c.from_sheet).collect();
        let mut made: Vec<(usize, Arc<Shape>)> = Vec::new();
        made.try_reserve_exact(positions.len()).map_err(|_| "there is not enough memory to save the new shapes".to_owned())?;
        for (pos, mixed) in positions {
            let Some(shape) = page.shapes.get(pos) else { continue };
            let one = Flattener {
                flat.flattened = flat.flattened.saturating_add(u64::from(copy.is_some()));
                made.extend(copy.map(|copy| (pos, copy)));
                continue;
            }
            let before_shape = work.price(shape);
            // The shape of the model stays beside its copy: charged before the copy is made, the copy at what the original holds as an upper bound of a
            // shape that is flattened and is then charged again at what it came to.
            work.charge(before_shape, before_shape)?;
            let entry = one.shape(shape, work)?;
            let made_bytes = work.price(&entry.flat);
            work.charge(0, made_bytes.saturating_sub(before_shape))?;
            flat.flattened = flat.flattened.saturating_add(1);
            made.push((pos, Arc::clone(&entry.flat)));
            kept.insert((page.id, shape.id), entry.made(shape, one.master_of(shape), glued.contains(&shape.id), selection));
        }
        if let Some(target) = page_mut(&mut out, page.id) {
            for (pos, shape) in made {
                if let Some(slot) = target.shapes.get_mut(pos) {
                    *slot = shape;
                }
            }
        }
        inside.extend(members.noted.into_inner().into_iter().map(|(id, lost)| ((page.id, id), lost)));
    }
    flat.notes = lost_notes(&dropped);
    flat.notes.extend(formulas_lost_words(work.formulas_lost));
    flat.made.entries = kept;
    flat.made.inside = inside;
    flat.made.context = Some(context);
    flat.steps = work.steps;
    flat.replaced = work.replaced;
    flat.doc = Some(out);
