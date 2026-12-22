    let view = View::fit_page(doc, page, PPI).unwrap();
    let mut renderer = Renderer::new();
    renderer.set_paper(None);
    renderer.render(doc, page, &view)
}

    doc.page(page).unwrap().sheet.cell("PageHeight").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap()
}

/// Whether the pixel at a place on the page (inches from the left and bottom edges) is ink: clearly there and clearly dark.
    let (col, row) = ((x * PPI) as usize, ((height - y) * PPI) as usize);
    let at = (row.min(r.height as usize - 1) * r.width as usize + col.min(r.width as usize - 1)) * 4;
    let p = &r.rgba_premul[at..at + 4];
    p[3] > 128 && u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) < 600
}

/// How many dark pixels a rectangle of the page holds: (left, bottom) to (right, top), in inches.
    let step = 1.0 / PPI;
    let mut n = 0;
    let mut y = bottom;
    while y < top {
        let mut x = left;
        while x < right {
            n += usize::from(ink_at(r, height, x, y));
            x += step;
        }
        y += step;
    }
    n
}

/// How many separate runs of ink a horizontal line of the page crosses between `from` and `to`.
    let (mut runs, mut was) = (0, false);
    let mut x = from;
    while x < to {
        let now = (-1..=1).any(|d| ink_at(r, height, x, y + f64::from(d) / PPI));
        runs += usize::from(now && !was);
        was = now;
        x += 1.0 / PPI;
    }
    runs
}

