    // A structure that runs from right to left is laid out in a mirror: every box read is seen through it, the layout runs left to right, and every box written is seen through it again.
    let mirror = right_to_left(page, s, dir)?;
    let ids = page.list_members_of(s.lanes)?;
    if ids.is_empty() {
        return Ok(None);
    }
    if ids.len() > MAX_LIST_MEMBERS {
        return Err(too_many(s.lanes, ids.len()));
    }
    let least = MIN_INCHES * k;
    let mut old: Vec<(u32, Screen)> = Vec::with_capacity(ids.len());
    for id in &ids {
        page.work.charge(2)?;
        let Some(b) = screen_of(page, *id)? else { return Ok(None) };
        if turned(page, *id) {
            return Ok(None);
        }
    let all = old.iter().skip(1).fold(old.first().map_or(Screen { l: 0.0, t: 0.0, r: 0.0, b: 0.0 }, |(_, b)| *b), |a, (_, b)| a.union(*b));
    let (l, t) = match (anchor, list_now) {
        (Anchor::List, Some(b)) => (b.l, b.t),
        (Anchor::Lanes, Some(b)) => (all.l.min(b.l), all.t.min(b.t)),
        (_, None) => (all.l, all.t),
    };
    let phase_ids = match s.phases {
        Some(list) if direction(page, list)?.is_some() => page.list_members_of(list)?,
        _ => Vec::new(),
    };
    if phase_ids.len() > MAX_LIST_MEMBERS {
        return Err(too_many(s.phases.unwrap_or(0), phase_ids.len()));
    }
    let mut phases: Vec<(u32, Screen)> = Vec::with_capacity(phase_ids.len());
    for id in &phase_ids {
        page.work.charge(2)?;
    let mut widths: Vec<f64> = phases.iter().map(|(_, b)| b.main(dir.turned()).max(0.0)).collect();
    if !phases.is_empty() {
        let n = widths.len();
        let absorber = match trigger {
            Trigger::Phase(id) => phases.iter().position(|(p, _)| *p == id).and_then(|i| if i + 1 < n { Some(i + 1) } else { i.checked_sub(1) }),
            _ => None,
        }
        .unwrap_or(n - 1);
        let others: f64 = widths.iter().enumerate().filter(|(i, _)| *i != absorber).map(|(_, w)| *w).sum();
        let mut want = len - others;
        if want < least {
            if matches!(trigger, Trigger::Phase(_)) {
                return Err(Problem::bad(format!(
                    "the phase after the one that was resized would be thinner than the least, {MIN_INCHES} inch: a phase is at least {MIN_INCHES} inch wide; make the room first"
                )));
            }
            len = others + least;
            want = least;
        }
        if let Some(w) = widths.get_mut(absorber) {
            *w = want;
        }
    }
    let mut writes: Vec<Write> = Vec::new();
    let mut moves: Vec<(u32, (f64, f64))> = Vec::new();
    let mut at = 0.0_f64;
    let mut lanes_box: Option<Screen> = None;
        let thick = o.main(dir).max(least);
        let to = match dir {
            Dir::Down => Screen { l, t: t + at, r: l + len, b: t + at + thick },
            Dir::Across => Screen { l: l + at, t, r: l + at + thick, b: t + len },
        };
        at += thick;
        lanes_box = Some(lanes_box.map_or(to, |b| b.union(to)));
        let (dx, dy) = (to.l - o.l, to.t - o.t);
        if dx.abs() > EPS || dy.abs() > EPS {
            moves.push((*id, (if mirror { -dx } else { dx }, -dy)));
        }
        let (still_w, still_h) = ((to.width() - o.width()).abs() <= EPS, (to.height() - o.height()).abs() <= EPS);
        if !(still_w && still_h) {
        }
    }
    let Some(lanes_box) = lanes_box else { return Ok(None) };
    let list_write = match list_now {
    // The phases: a band along the first side of the lanes, each phase as high (or wide) as the band and the lanes together.
    let mut whole = lanes_box;
    let phase_list_now = match s.phases {
        None => None,
    };
    if let Some(list) = s.phases.filter(|_| !phases.is_empty()) {
        let band = phase_band(page, list)?;
        let mut at = 0.0_f64;
        let mut band_box: Option<Screen> = None;
        for ((id, o), w) in phases.iter().zip(&widths) {
            let mut to = match dir {
                Dir::Down => Screen { l: l + at, t: t - band, r: l + at + w, b: lanes_box.b },
                Dir::Across => Screen { l: l - band, t: t + at, r: lanes_box.r, b: t + at + w },
            };
            // A phase of a file keeps how far it stands out before the lanes and how far it reaches across them, as it did against the lanes' box.
            if let Some(now) = list_now
                && own_role(page, *id)?.is_none()
            {
                to = match dir {
                    Dir::Down => Screen { t: lanes_box.t - (now.t - o.t), b: lanes_box.b + (o.b - now.b), ..to },
                    Dir::Across => Screen { l: lanes_box.l - (now.l - o.l), r: lanes_box.r + (o.r - now.r), ..to },
                };
            }
            at += w;
            band_box = Some(band_box.map_or(to, |b| b.union(to)));
                writes.push(write);
            }
            whole = whole.union(band_box);
        }
    }
    if let Some(frame) = s.frame
        && let Some(real) = screen_of(page, frame)?
    {
        // DiaCraft's frame is the box of its lists; a frame of a file keeps the room it had round them (a title, a margin), side by side.
        let of_file = own_role(page, frame)?.is_none();
        let held = list_now.map(|lanes| phase_list_now.map_or(lanes, |p| lanes.union(p))).filter(|_| of_file);
        let to = match held {
            Some(h) => Screen {
                l: whole.l - (h.l - now.l).max(0.0),
                t: whole.t - (h.t - now.t).max(0.0),
                r: whole.r + (now.r - h.r).max(0.0),
                b: whole.b + (now.b - h.b).max(0.0),
            },
            None => whole,
        };
        // The bars are added after the mirror: they stay on the sides they are on.
        if let Some(write) = write_for(page, frame, real, to)? {
            writes.push(write);
        }
    }
