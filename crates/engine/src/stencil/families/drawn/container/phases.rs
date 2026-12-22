    let (w, h, zero) = (co("Width", width), co("Height", height), co("0", 0.0));
    let share_w = |k: f64| co(&format!("Width*{}", number_text(k)), width * k);
    let share_h = |k: f64| co(&format!("Height*{}", number_text(k)), height * k);
    let part = |amount: f64, whole: f64| if whole > 0.0 { (amount / whole).clamp(0.0, 1.0) } else { 0.0 };
    // The box of a band `depth` deep along `on`, short of the heading strip where it runs into it: two filled sections that overlap make a hole of the overlap (the fill is even-odd
    // across sections), so the edge band stops where the strip begins.
    let strip_x = (part(band, width), side == Side::Left, side == Side::Right);
    let strip_y = (part(band, height), side == Side::Bottom, side == Side::Top);
    let band_box = |on: Side, depth: f64, clear: bool| -> [Co; 4] {
        let (sx, s_left, s_right) = strip_x;
        let (sy, s_bottom, s_top) = strip_y;
        let (lo_x, hi_x) = if clear {
            (if s_left { share_w(sx) } else { zero.clone() }, if s_right { share_w(1.0 - sx) } else { w.clone() })
        } else {
            (zero.clone(), w.clone())
        };
        let (lo_y, hi_y) = if clear {
            (if s_bottom { share_h(sy) } else { zero.clone() }, if s_top { share_h(1.0 - sy) } else { h.clone() })
        } else {
            (zero.clone(), h.clone())
        };
        match on {
            Side::Top => [lo_x, share_h(1.0 - part(depth, height)), hi_x, h.clone()],
            Side::Bottom => [lo_x, zero.clone(), hi_x, share_h(part(depth, height))],
            Side::Left => [zero.clone(), lo_y, share_w(part(depth, width)), hi_y],
            Side::Right => [share_w(1.0 - part(depth, width)), lo_y, w.clone(), hi_y],
        }
    };
    let edge = if style.bars == Bars::StripAndEdge { Some((edge_side(side), band * EDGE_SHARE, true)) } else { None };
    for (on, depth, clear) in std::iter::once((side, band, false)).chain(edge) {
        let [x0, y0, x1, y1] = band_box(on, depth, clear);
    if matches!(style.frame, Frame::Plain | Frame::Heavy | Frame::Dashed) {
        geometry.push(section_filled(
            true,
            !barred,
            &[(zero.clone(), zero.clone()), (w.clone(), zero.clone()), (w.clone(), h.clone()), (zero.clone(), h.clone())],
        ));
    }
    if style.frame == Frame::Brackets {
        // Each corner: two arms of a fifth of the shorter side, drawn out and back so that they enclose nothing.
        let arm = 0.2 * width.min(height);
        let (ax, ay) = (part(arm, width), part(arm, height));
        let (near_x, far_x, near_y, far_y) = (share_w(ax), share_w(1.0 - ax), share_h(ay), share_h(1.0 - ay));
        let corners: [[(Co, Co); 3]; 4] = [
            [(near_x.clone(), zero.clone()), (zero.clone(), zero.clone()), (zero.clone(), near_y.clone())],
            [(far_x.clone(), zero.clone()), (w.clone(), zero.clone()), (w.clone(), near_y.clone())],
            [(w.clone(), far_y.clone()), (w.clone(), h.clone()), (far_x, h.clone())],
            [(zero.clone(), far_y), (zero.clone(), h.clone()), (near_x, h.clone())],
        ];
        for [a, corner, c] in corners {
    let ends: [(Co, Co); 2] = if side.is_vertical() {
        [(zero.clone(), h.clone()), (w.clone(), h.clone())]
    } else {
        [(zero.clone(), zero.clone()), (zero.clone(), h.clone())]
    };
        Some(edge_cell(
            0,
            match side {
                Side::Top | Side::Right => 1,
                Side::Bottom => 3,
                Side::Left => 2,
            },
        ))
    } else {
        None
    let ends: [(Co, Co); 2] = match side {
        Side::Top => {
            let y = share_h(1.0 - part(band, height));
            [(zero.clone(), y.clone()), (w.clone(), y)]
        }
        Side::Bottom => {
            let y = share_h(part(band, height));
            [(zero.clone(), y.clone()), (w.clone(), y)]
        }
        Side::Left => {
            let x = share_w(part(band, width));
            [(x.clone(), zero.clone()), (x, h.clone())]
        }
        Side::Right => {
            let x = share_w(1.0 - part(band, width));
            [(x.clone(), zero.clone()), (x, h.clone())]
        }
    };
