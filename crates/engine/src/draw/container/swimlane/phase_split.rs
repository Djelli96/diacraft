    let p = Page::read(doc, page)?;
    let dir = direction(&p, s.lanes)?.ok_or_else(|| not_part(s.lanes))?;
    // Phases that run across a flowchart from right to left are split as they are seen in a mirror.
    let mirrored = backwards && dir == Dir::Down;
    let seen = |b: Screen| if mirrored { b.mirrored() } else { b };
    let list_id = s.phases.ok_or_else(|| Problem::failed("the structure lost its phases"))?;
    let order = p.list_members_of(list_id)?;
    if order.len() >= MAX_NEW {
        return Err(Problem::failed(format!("a phase list holds at most {MAX_NEW} phases")));
    }
        Some(t) => t,
        None => *order.last().ok_or_else(|| Problem::bad("the list of phases has no phase to split"))?,
    };
    let index_of = order.iter().position(|m| *m == reference).unwrap_or(0);
    let now = seen(p.bounds(reference)?.map(Screen::of).ok_or_else(|| Problem::failed(format!("phase {reference} has no box")))?);
    let least = MIN_INCHES * p.k;
    // The phase is `width` wide along the lanes, beginning at `start`.
    let (start, width) = match dir {
        Dir::Down => (now.l, now.width()),
        Dir::Across => (now.t, now.height()),
    };
        Some(a) => {
            let a = checked("at", a)?;
            let along = match dir {
                Dir::Down if mirrored => -a,
                Dir::Down => a,
                Dir::Across => -a,
            };
            along - start
        }
        None => width / 2.0,
    };
    if first < least || width - first < least {
        return Err(Problem::bad(format!("a phase is at least {MIN_INCHES} inch wide, and splitting it there leaves a part thinner than that")));
    }
    // `Before` gives the first part to the new phase and the second to the one split; `After` the other way round.
        Place::After => ((start, start + first), (start + first, start + width)),
        Place::Before => ((start + first, start + width), (start, start + first)),
    };
    let boxed = |(a, b): (f64, f64)| {
        seen(match dir {
            Dir::Down => Screen { l: a, r: b, ..now },
            Dir::Across => Screen { t: a, b, ..now },
        })
    };
    let usual = if backwards { mirrored_side(phase_side(dir)) } else { phase_side(dir) };
    let side = side_beside(&p, reference, usual)?;
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if count >= MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    // Its title strip is as deep as the one beside it, which a structure with a band of its own keeps on its phases.
    let usual = BAND_INCHES * p.k;
    let strip = outline_of(&p, reference)?.map_or(usual, |(_, _, _, deep)| deep);
    if (strip - usual).abs() > 1.0e-9 {
        keep_strip(&mut shape, strip);
    }
    insert_at(doc, page, put_at, shape)?;
    let (reference, rect) = to_write;
    write_box(doc, page, reference, rect)?;
    let graph = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        graph.list_put(&p, list_id, new, Some(index))?;
        graph
    };
    graph.write(doc, page)?;
