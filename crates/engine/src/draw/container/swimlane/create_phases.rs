    // A margin the caller gives, in paper inches, goes to the frame and to every lane; without one they take a new structure's.
    let margin = match req.margin {
        Some(m) => {
            let m = checked("margin", m)?;
            if m < 0.0 {
                return Err(Problem::bad("`margin` must not be negative"));
            }
            Some(m * k)
        }
        None => None,
    };
    let own_band = match req.phase_band {
        Some(b) => {
            let b = checked("phase_band", b)?;
            let (from, to) = PHASE_BAND_LIMITS;
            if !(from..=to).contains(&b) {
                return Err(Problem::bad(format!("`phase_band` must be from {from} to {to} inches")));
            }
            Some(b * k)
        }
        None => None,
    };
    let least = MIN_INCHES * k;
    let mut starts: Vec<f64> = Vec::with_capacity(req.lanes.saturating_add(1));
    starts.push(0.0);
    for i in 0..req.lanes {
        let own = match req.thicknesses.get(i) {
            Some(t) => checked("thicknesses", *t)?,
            None => thickness,
        };
        if own < least {
            return Err(least_words("each of `thicknesses`"));
        }
        let at = starts.last().copied().unwrap_or(0.0) + own;
        if !at.is_finite() {
            return Err(Problem::bad("the lanes are too thick together"));
        }
        starts.push(at);
    }
    let n_shapes = 2 + req.lanes + if req.phases > 0 { 1 + req.phases } else { 0 };
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if count.saturating_add(n_shapes) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let mut next = highest.max(req.above);
    let mut fresh = |what: &str| -> Result<u32, Problem> {
        next = next.checked_add(1).ok_or_else(|| Problem::failed(format!("no shape ids are left on the page for the {what}")))?;
        Ok(next)
    };
    let (frame_id, lane_list_id) = (fresh("frame")?, fresh("lane list")?);
    let lane_ids: Vec<u32> = (0..req.lanes).map(|_| fresh("lane")).collect::<Result<_, _>>()?;
    let (phase_list_id, phase_ids) = if req.phases > 0 {
        let list = fresh("phase list")?;
        (Some(list), (0..req.phases).map(|_| fresh("phase")).collect::<Result<Vec<u32>, _>>()?)
    } else {
        (None, Vec::new())
    };
    let (l, t) = (left, -top);
    let band = BAND_INCHES * k;
    let lane_box = |i: usize| {
        let a = starts.get(i).copied().unwrap_or(thickness * i as f64);
        let b = starts.get(i + 1).copied().unwrap_or(a + thickness);
        match req.dir {
            Dir::Down => Screen { l, t: t + a, r: l + length, b: t + b },
            Dir::Across => Screen { l: l + a, t, r: l + b, b: t + length },
        }
    };
    let lanes_box = (0..req.lanes).map(lane_box).reduce(Screen::union).ok_or_else(|| Problem::failed("a structure with no lanes"))?;
    let phase_widths = vec![length / req.phases.max(1) as f64; req.phases];
    let (phase_boxes, band_box) = band_boxes(req.dir, lanes_box, phase_band, &phase_widths);
    let whole = band_box.map_or(lanes_box, |b| lanes_box.union(b));
    // The frame holds the lists, and each list names it back.
    let mut frame_ties = Ties::default();
        frame_ties.add(MEMBERS, list);
    }
    set_ties(&mut frame, &frame_ties);
    set_ties(&mut lane_list, &ties);
    shapes.push(lane_list);
            let mut ties = Ties::default();
            ties.add(IN_LIST, list_id);
            // A title strip is no thicker than the band it lies in.
                keep_strip(&mut phase, strip);
            }
            set_ties(&mut phase, &ties);
            shapes.push(phase);
        }
    }
        set_ties(&mut lane, &ties);
        shapes.push(lane);
    }
    let list = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    for (at, shape) in shapes.into_iter().enumerate() {
        list.insert_shape(at, Arc::new(shape)).map_err(|_| Problem::failed("the page's list of shapes is too long"))?;
    }
