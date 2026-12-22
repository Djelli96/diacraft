    let side = Path::from(f.at((0.1, 0.85)).0, f.at((0.1, 0.85)).1)
        .line(f.at((0.1, 0.15)).0, f.at((0.1, 0.15)).1)
        .line(f.at((0.9, 0.85)).0, f.at((0.9, 0.85)).1);
    if body {
        p.path(side.line(f.at((0.1, 0.85)).0, f.at((0.1, 0.85)).1));
        p.path(oval(f, 0.5, 0.85, 0.4, 0.12));
    } else {
        p.path(side.open());
        p.path(oval(f, 0.5, 0.85, 0.4, 0.12).open());
    }
}

/// A gear: a ring of eight teeth round a hole.
    let mut points = Vec::with_capacity(32);
    for k in 0..8 {
        let a = f64::from(k) * std::f64::consts::TAU / 8.0;
        for (da, r) in [(-0.2, 0.32), (-0.12, 0.45), (0.12, 0.45), (0.2, 0.32)] {
            points.push((0.5 + r * (a + da).same_cos(), 0.5 + r * (a + da).same_sin()));
        }
    }
    p.path(poly(f, &points).open());
    p.path(oval(f, 0.5, 0.5, 0.13, 0.13).open());
}

/// A handset: a curved grip with an ear and a mouth piece.
    p.path(poly(f, &[(0.05, 0.25), (0.3, 0.25), (0.35, 0.45), (0.65, 0.45), (0.7, 0.25), (0.95, 0.25), (0.9, 0.65), (0.1, 0.65)]).open());
}

/// A key: a ring bow and a toothed shaft.
    p.path(oval(f, 0.25, 0.5, 0.2, 0.25).open());
    p.path(run(f, &[(0.45, 0.5), (0.95, 0.5), (0.95, 0.35)]));
    p.path(strokes(f, &[((0.78, 0.5), (0.78, 0.38))]));
}

/// A padlock.
    p.path(arc(f, (0.25, 0.5), (0.5, 0.95), (0.75, 0.5)));
    p.path(rect(f, 0.12, 0.05, 0.88, 0.5));
    p.path(oval(f, 0.5, 0.28, 0.06, 0.06).open());
}

/// A low box with a row of ports along its face.
    p.path(rect(f, 0.4, 0.08, 0.6, 0.28));
    p.path(rect(f, 0.22, 0.0, 0.78, 0.08));
    if deep {
        p.path(poly(f, &[(0.12, 0.3), (0.88, 0.3), (0.95, 0.4), (0.95, 0.9), (0.88, 1.0), (0.12, 1.0), (0.05, 0.9), (0.05, 0.4)]));
    } else {
        p.path(rect(f, 0.0, 0.3, 1.0, 1.0));
    }
    p.path(rect(f, 0.1, 0.38, 0.9, 0.92).open());
}

