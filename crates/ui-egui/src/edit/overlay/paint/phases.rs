        let delta = gesture.move_delta();
        for item in ids.iter().filter_map(|id| scene.get(*id)).filter(|i| i.moves_by_itself()) {
            // The ghost of a shape goes only where its move locks let it: where the release puts it.
            let (dx, dy) = gesture.gone(item.id, delta);
            for path in preview_paths(item) {
                let moved: Vec<P> = path.iter().map(|p| (p.0 + dx, p.1 + dy)).collect();
                let points = screen_path(cx, &moved);
                fill_path(painter, t, &points);
            }
        }
        paint_marks(painter, t, cx, &gesture.landing.marks);
        // Where Members and Separators would join a classifier list (`list_place.rs`).
        // The group that will take the shapes if the button comes up now.
        self.paint_group_mark(painter, t, cx, gesture.landing.group);
    }
        // The guide is drawn where it goes by `paint_guides`; the shapes glued to it go with it.
        let by = match &gesture.mode {
            Mode::Guide { axis, at, .. } => gesture.landing.guide_at.map(|to| if *axis == Axis::X { (to - at, 0.0) } else { (0.0, to - at) }),
            Mode::GuidePoint { at, .. } => gesture.landing.guide_point.map(|to| (to.0 - at.0, to.1 - at.1)),
            _ => None,
        };
        let Some((dx, dy)) = by else { return };
        for item in held.iter().filter_map(|id| scene.get(*id)) {
            for path in preview_paths(item) {
                let moved: Vec<P> = path.iter().map(|p| (p.0 + dx, p.1 + dy)).collect();
                let points = screen_path(cx, &moved);
                fill_path(painter, t, &points);
        // The drag works in the shape's own frame, so a turned shape's preview is turned too.
        let (lo, hi) = gesture.new_frame(*handle, *basis);
        let (w0, h0) = (basis.w.max(1e-9), basis.h.max(1e-9));
        let (sx, sy) = ((hi.0 - lo.0) / w0, (hi.1 - lo.1) / h0);
        for item in preview_items(scene, &[*id]) {
            for path in preview_paths(item) {
                let scaled: Vec<P> = path
                    .iter()
                    .map(|p| {
                        let q = basis.to_local(*p);
                        basis.to_page((lo.0 + q.0 * sx, lo.1 + q.1 * sy))
                    })
                    .collect();
                let points = screen_path(cx, &scaled);
                fill_path(painter, t, &points);
            }
        }
        dashed(painter, &screen_path(cx, &basis.corners_of(lo, hi)), Stroke::new(1.0, t.edit_line), true);
        paint_marks(painter, t, cx, &gesture.landing.marks);
    }
        let to = gesture.turn_to(cx, *pin, *grab, *start);
        for item in preview_items(scene, &[*id]) {
            for path in preview_paths(item) {
                let turned: Vec<P> = path.iter().map(|p| geom::turned_about(*p, *pin, to - *start)).collect();
                let points = screen_path(cx, &turned);
                fill_path(painter, t, &points);
            }
        }
        // The pin the shape turns about, and the line from it to the pointer.
        let (at, pointer) = (cx.screen_at(*pin), cx.screen_at(gesture.now));
        painter.extend(Shape::dashed_line(&[at, pointer], Stroke::new(1.0, t.edit_line), DASH, GAP));
        // The angle another shape has, or the step, that the turn comes to.
        paint_marks(painter, t, cx, &gesture.landing.marks);
    }
        // Each shape goes as `shape.resize` with `ids` leaves it (`set_stretch.rs`): its middle where the stretch that takes the joint box to the box the
        // handle makes puts it, its own width and height scaled by the lengths that stretch gives its axes (a kept axis by 1, a shape locked in proportion by one factor),
        // its angle kept; a shape its locks leave alone stays.
        let (nlo, nhi) = gesture.new_joint(*handle, *basis, *margin);
        let stretch = Stretch { lo: basis.origin, nlo, s: ((nhi.0 - nlo.0) / basis.w.max(1e-9), (nhi.1 - nlo.1) / basis.h.max(1e-9)) };
        let mut joint: Vec<P> = Vec::new();
        for top in ids.iter().filter_map(|id| scene.get(*id)) {
            let go = stretch.go(top);
            joint.extend(select_look::joint_points(top).into_iter().map(|p| go.point(&stretch, p)));
        }
        for (item, go) in stretched_items(scene, ids, &stretch) {
            for path in preview_paths(item) {
                let moved: Vec<P> = path.iter().map(|p| go.point(&stretch, *p)).collect();
                let points = screen_path(cx, &moved);
                fill_path(painter, t, &points);
            }
        }
        // The box the shapes make once they have gone: the box the handle makes when every shape is stretched, else the box that holds them.
        let (blo, bhi) = geom::bounds_of(&joint).unwrap_or((nlo, nhi));
        let box_corners = [blo, (bhi.0, blo.1), bhi, (blo.0, bhi.1)];
        dashed(painter, &screen_path(cx, &box_corners), Stroke::new(1.0, t.edit_line), true);
        paint_marks(painter, t, cx, &gesture.landing.marks);
    }
        // The shapes turn as one about the middle of their joint box, by the step the preview shows.
        let by = gesture.landing.turn.filter(|_| gesture.landing.worked_out()).map_or(0.0, |turning| turning.to);
        for item in preview_items(scene, ids) {
            for path in preview_paths(item) {
                let turned: Vec<P> = path.iter().map(|p| geom::turned_about(*p, *pin, by)).collect();
                let points = screen_path(cx, &turned);
                fill_path(painter, t, &points);
            }
        }
        let (at, pointer) = (cx.screen_at(*pin), cx.screen_at(gesture.now));
        painter.extend(Shape::dashed_line(&[at, pointer], Stroke::new(1.0, t.edit_line), DASH, GAP));
