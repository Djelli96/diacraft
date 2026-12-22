    parts: Vec<(u32, Rect)>,
    moves: Vec<(u32, (f64, f64))>,
    sides: Vec<(u32, Side)>,
    lists: Vec<(usize, u32, Dir)>,
    said: Vec<(usize, &'static str, f64)>,
}
    }
    let lanes = p.list_members_of(s.lanes)?;
    let phases = match s.phases {
        Some(list) => p.list_members_of(list)?,
        None => Vec::new(),
    };
    if lanes.len() > MAX_LIST_MEMBERS || phases.len() > MAX_LIST_MEMBERS {
        return Err(Problem::failed(format!("a list of more than {MAX_LIST_MEMBERS} members is not turned")));
    }
    let mut parts = Unique::new();
    for id in s.frame.iter().chain(std::iter::once(&s.lanes)).chain(s.phases.iter()).chain(&lanes).chain(&phases) {
        parts.push(*id);
    }
    let parts = parts.into_vec();
    // A part another program drew has its label, and the look of its sides, in its own cells: a turn would leave them lying across it.
    for part in &parts {
            return Err(Problem::bad(format!(
                "shape {part} of this cross-functional flowchart was drawn by another program, and its label and sides are drawn by its own cells, which a turn would leave across it: \
                 Orientation turns the swimlanes DiaCraft made"
            )));
        }
    }
    let mut boxes: Vec<(u32, Screen)> = Vec::with_capacity(parts.len());
    for part in &parts {
        if p.sheet(*part).is_some_and(|sh| p.reader.pose(&sh).is_turned_or_flipped()) {
            return Err(Problem::failed(format!("shape {part} is turned or flipped, so the structure is not turned")));
        }
        boxes.push((*part, b));
    }
    // A styled structure's bars keep their sides (the title bar stays across the top or down the left): the lists turn about their own top left corner, and the frame is their turned box
    // with the bars round it again. A pool's name strip turns with the structure.
    let barred = match s.frame {
        _ => None,
    };
    if barred.is_some() {
        boxes.retain(|(part, _)| Some(*part) != s.frame);
    }
    let whole = boxes
        .iter()
        .skip(1)
        .fold(boxes.first().map(|(_, b)| *b), |a, (_, b)| a.map(|a| a.union(*b)))
        .ok_or_else(|| Problem::failed("a structure with no shape"))?;
    let (pl, pt) = (whole.l, whole.t);
    // What the lanes hold, nested ones too: each shape's middle goes over the diagonal, its size stays.
    let part_set: HashSet<u32> = parts.iter().copied().collect();
    let mut moves: Vec<(u32, (f64, f64))> = Vec::with_capacity(held.len());
    for h in held.iter().filter(|h| !part_set.contains(h)) {
        let Some(b) = p.bounds(*h)?.map(Screen::of) else { continue };
        let (cx, cy) = (b.l.midpoint(b.r), b.t.midpoint(b.b));
        let (nx, ny) = (pl + (cy - pt), pt + (cx - pl));
        moves.push((*h, (nx - cx, -(ny - cy))));
    }
    let turned_box = |b: Screen| Screen { l: pl + (b.t - pt), t: pt + (b.l - pl), r: pl + (b.b - pt), b: pt + (b.r - pl) };
    let mut sides: Vec<(u32, Side)> = Vec::new();
    // The rows of the specification that say which way a part runs go with it, where a part holds them.
    let mut said: Vec<(usize, &'static str, f64)> = Vec::new();
        sides.push((*lane, side));
        if let Some(at) = p.at(*lane) {
            if holds(*lane, "HeadingSide") {
                said.push((at, "HeadingSide", if side == Side::Left { 1.0 } else { 0.0 }));
            }
            if holds(*lane, "ListDirection") {
                said.push((at, "ListDirection", if side == Side::Top { 0.0 } else { 2.0 }));
            }
        }
    }
    for (list, way) in std::iter::once((s.lanes, want)).chain(s.phases.map(|list| (list, want.turned()))) {
        if let Some(at) = p.at(list)
            && holds(list, LIST_DIRECTION_ROW)
        {
            said.push((at, LIST_DIRECTION_ROW, if way == Dir::Down { 2.0 } else { 0.0 }));
        }
    }
    // A pool's name strip goes with the structure: left and top change places.
    if let Some(frame) = s.frame
    }
    let mut lists: Vec<(usize, u32, Dir)> = Vec::new();
    if let Some(at) = p.at(s.lanes) {
        lists.push((at, s.lanes, want));
    }
    if let (Some(list), Some(at)) = (s.phases, s.phases.and_then(|l| p.at(l))) {
        lists.push((at, list, want.turned()));
    }
    if !turn.moves.is_empty() {
        let mut paths = Vec::with_capacity(turn.moves.len());
        for (id, d) in &turn.moves {
            paths.push((*id, require_shape(doc, page, *id)?, *d));
        }
        crate::draw::shapes::write_moves(doc, page, &paths)?;
    }
    // The outlines are made again for the boxes the parts have turned to (and the strips go with them): the sides are put by `container.heading` after the boxes are written.
    let outlines: Vec<Option<Outline>> = {
        let p = Page::read(doc, page)?;
        let mut out = Vec::with_capacity(turn.parts.len());
        for (part, _) in &turn.parts {
            out.push(outline_of(&p, *part)?);
        }
        out
    };
    let size = doc.page(page).map_or(0, |pg| pg.shapes.len());
    for ((part, to), outline) in turn.parts.iter().zip(outlines) {
        work.charge(16 + size / 64)?;
        crate::draw::shapes::resize_cells(doc, page, *part, to.x0, to.y0, to.width(), to.height())?;
        if let Some((at, style, side, band)) = outline {
        }
    }
    for (at, _, dir) in &turn.lists {
        put_row(doc, page, *at, DIRECTION_ROW, number_cell(dir.number()))?;
    }
    for (at, row, value) in &turn.said {
        put_row(doc, page, *at, row, number_cell(*value))?;
    }
    set_sides(doc, page, by_side(turn.sides))?;
    let touched: Vec<u32> = turn.parts.iter().map(|(id, _)| *id).chain(turn.moves.iter().map(|(id, _)| *id)).collect();
