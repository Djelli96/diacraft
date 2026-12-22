    (CENTRE.0 - half, CENTRE.1 - half, CENTRE.0 + half, CENTRE.1 + half)
}

/// The shape alone, drawn round its centre.
    render_window(s.document().unwrap(), first_page(s), around_centre(HALF))
}

    let (x0, _, x1, y1) = window;
    let mut view = View::fit_page(doc, page, PPI).unwrap();
    view.to_px = kurbo::Affine::new([PPI, 0.0, 0.0, -PPI, -x0 * PPI, y1 * PPI]);
    view.width = ((x1 - x0) * PPI).ceil() as u32;
    view.height = ((window.3 - window.1) * PPI).ceil() as u32;
    let mut renderer = Renderer::new();
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let frame = renderer.render(doc, page, &view);
    assert!(frame.skipped.is_empty(), "everything was drawn: {:?}", frame.skipped);
    frame
}

    let (col, row) = (((HALF + dx) * PPI) as usize, ((HALF - dy) * PPI) as usize);
    let at = (row.min(r.height as usize - 1) * r.width as usize + col.min(r.width as usize - 1)) * 4;
    let p = &r.rgba_premul[at..at + 4];
    [p[0], p[1], p[2], p[3]]
}

/// Ink: a pixel clearly darker than white.
    u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) < 300
}

/// Paper: a pixel clearly lighter than a line is.
    u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) > 600
}

/// The box, in offsets from the centre, of the pixels that differ between two pictures of the same window: `None` when they are the same.
    assert_eq!((a.width, a.height), (b.width, b.height), "the same window");
    let (mut left, mut right, mut top, mut bottom) = (usize::MAX, 0, usize::MAX, 0);
    let width = a.width as usize;
    for (at, (p, q)) in a.rgba_premul.as_chunks::<4>().0.iter().zip(b.rgba_premul.as_chunks::<4>().0.iter()).enumerate() {
        if p.iter().zip(q).any(|(x, y)| (i32::from(*x) - i32::from(*y)).abs() > 8) {
            let (col, row) = (at % width, at / width);
            left = left.min(col);
            right = right.max(col);
            top = top.min(row);
            bottom = bottom.max(row);
        }
    }
    (right >= left && bottom >= top)
        .then(|| (left as f64 / PPI - HALF, HALF - (bottom as f64 + 1.0) / PPI, (right as f64 + 1.0) / PPI - HALF, HALF - top as f64 / PPI))
}

/// Whether `inner` is within `outer` grown by `slack` inches.
    inner.0 >= outer.0 - slack && inner.1 >= outer.1 - slack && inner.2 <= outer.2 + slack && inner.3 <= outer.3 + slack
}

/// A square of `size` inches round the offset (`x`, `y`).
