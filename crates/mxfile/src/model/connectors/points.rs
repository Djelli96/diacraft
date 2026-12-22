
/// A point the reader adds for a fixed end: where it is in the box, in px from the top-left corner (y down).
#[derive(Clone, Copy, Debug, PartialEq)]
}

/// The outward normal of the side of the box that `at` is nearest, as the model's `DirX` and `DirY` (y up): ties go in the order top, right, bottom, left.
    let (left, right, top, bottom) = (at.x, w - at.x, at.y, h - at.y);
    let mut best = ((0.0, 1.0), top);
    for (dir, gap) in [((1.0, 0.0), right), ((0.0, -1.0), bottom), ((-1.0, 0.0), left)] {
        // NaN is no nearer than anything: `<` is false for it.
        if gap < best.1 {
            best = (dir, gap);
        }
    }
    best.0
}

/// The rows of a shape's own that a `Base` is, as the `Connection` section's rows (`IX` from 0). `w` and `h` are the box's size in inches.
    match base {
        Base::Standard => {
            let fixed = [(0.5, 1.0, (0.0, 1.0)), (0.0, 0.5, (-1.0, 0.0)), (0.5, 0.0, (0.0, -1.0)), (1.0, 0.5, (1.0, 0.0))];
            fixed
                .iter()
                .enumerate()
                .map(|(ix, (fx, fy, dir))| {
                    let cells = vec![
                        ("X", forms.share("Width", *fx, w)?),
                        ("Y", forms.share("Height", *fy, h)?),
                })
                .collect()
        }
        Base::List(list) => list
            .iter()
            .enumerate()
            .map(|(ix, c)| {
                let (u, v) = c.shares(w * 100.0, h * 100.0);
                let at = Pt { x: u * w * 100.0 + c.dx, y: v * h * 100.0 + c.dy };
                let dir = outward(at, w * 100.0, h * 100.0);
                let cells = vec![
                    ("X", shifted(forms, "Width", u, w, c.dx / 100.0)?),
                    ("Y", shifted(forms, "Height", 1.0 - v, h, -c.dy / 100.0)?),
            })
            .collect(),
        Base::None => Ok(Vec::new()),
    }
}

/// The row the reader adds for a point `a` of a box of `w` by `h` inches, with the index `ix`: a share of the box in each direction, so that a resize keeps the point on it.
    let (wp, hp) = (w * 100.0, h * 100.0);
    let share = |p: f64, size: f64| if size > 0.0 { p / size } else { 0.0 };
    let (u, v) = (share(a.at.x, wp), share(a.at.y, hp));
}

/// The cell `of * share` (a share of `Width` or `Height`, which is `size` inches) plus `offset` inches: the constant for a share of 0, `of` bare for 1, and a sum when there is an offset.
    let share = if share.is_finite() { share } else { 0.0 };
    let base = if share == 0.0 {
        None
    } else if share == 1.0 {
        Some(of.to_owned())
    } else if share < 0.0 {
    };
    let total = share * size + offset;
    match (base, offset == 0.0) {
        (Some(b), true) => forms.length(&b, total),
        (Some(b), false) => {
            let sign = if offset < 0.0 { '-' } else { '+' };
        }
    }
}

/// The `Connection` section of a shape: its own rows and the rows the reader added, `IX` from 0. `None` when it has no row.
    let mut rows = base_rows(forms, base, w, h)?;
    let first = u32::try_from(base.count()).unwrap_or(u32::MAX);
    for (k, a) in added.iter().enumerate() {
        rows.push(added_row(forms, first.saturating_add(u32::try_from(k).unwrap_or(u32::MAX)), a, w, h)?);
    }
    if rows.is_empty() {
        return Ok(None);
    }
    let mut section = Section::new("Connection", None);
    section.rows = rows.into();
    Ok(Some(Arc::new(section)))
}

