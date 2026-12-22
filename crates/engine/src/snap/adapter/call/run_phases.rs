        let shape_snap = snapping && !page.inhibit;
        let placing = shape_snap && query.using == Use::Place;
        let kinds = if matches!(query.subject, Subject::Edges(..)) {
            Kinds::default()
        } else {
            Kinds {
                connection_points: (gluing && settings.glue_connection_points) || (placing && settings.snap_connection_points),
                handles: (gluing && settings.glue_handles) || (placing && settings.snap_handles),
                vertices: (gluing && settings.glue_vertices) || (placing && settings.snap_vertices),
                outline: (gluing && settings.glue_geometry) || (placing && settings.snap_geometry),
                crossings: settings.intersections && shape_snap,
            }
        };
        let kinds = match opts.outline {
            OutlineMode::Normal => kinds,
            OutlineMode::Without => Kinds { outline: false, ..kinds },
            OutlineMode::Alone => Kinds { outline: kinds.outline, ..Kinds::default() },
        };
        let lines_up = shape_snap && (settings.alignment_box || settings.dynamic_grid);
        let objects = lines_up || kinds.any();
        let guides = (snapping && settings.guides && !page.inhibit) || (gluing && settings.glue_guides && !page.inhibit);
        let rules = Rules {
            kinds,
            lines_up,
            spacing: shape_snap && settings.dynamic_grid && matches!(query.subject, Subject::Box(_)),
            size: shape_snap && policy.size_match && lines_up && matches!(query.subject, Subject::Edges(..)),
            angle: false,
            step: false,
            guides,
            guide_points: guides && !page.points.is_empty(),
            margins: shape_snap && settings.dynamic_grid && page.size.0 > 0.0 && page.size.1 > 0.0,
            grid: snapping && settings.grid,
            ruler: snapping && settings.ruler,
        };
        let (k, zoom, scaling) = (page.k, query.zoom, self.extras.scaling.unwrap_or(1.0));
        let lattices: Vec<cs::Lattice> = [
                .grid
                .then(|| lattice(page.grid.grid(Axis::X, k, zoom, scaling), page.grid.grid(Axis::Y, k, zoom, scaling), cs::Kind::Grid))
                .flatten(),
        ]
        .into_iter()
        .flatten()
        .collect();
        let own: Vec<Point> = match query.subject {
            Subject::Box(_) if opts.outline != OutlineMode::Alone => {
                query.own_points.iter().filter(|p| p.0.is_finite() && p.1.is_finite()).take(MAX_OWN_POINTS).map(|p| Point::new(p.0, p.1)).collect()
            }
            _ => Vec::new(),
        };
        let subject = match query.subject {
            Subject::Point(p) => cs::Subject::Point { at: Point::new(p.0, p.1), base: None },
            Subject::Box(r) if opts.nudge.is_some() => {
                let n = opts.nudge.unwrap_or(Nudge { axis: Axis::X, forward: true, tick: 0.0 });
                cs::Subject::Nudge {
                    axis: axis_of(n.axis),
                    forward: n.forward,
                    reach: cs::NudgeReach::Anywhere,
                    fallback: n.tick,
                }
            }
            // A box with a frame of its own aligns by its own sides as well as by the box round its paths, which is the rect it is asked by.
            Subject::Box(r) => cs::Subject::Box {
                moving: cs::Edges { u_min: e.left, u_max: e.right, v_min: e.bottom, v_max: e.top },
            },
        };
            constraint: opts.constraint,
            rounding: cs::Rounding::None,
        if opts.nudge.is_some() && out.hits.is_empty() && res.delta.x.is_finite() && res.delta.y.is_finite() {
            (out.dx, out.dy) = (res.delta.x, res.delta.y);
        }
