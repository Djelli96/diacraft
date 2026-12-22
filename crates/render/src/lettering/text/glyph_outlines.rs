        let lying = if run.turned { Affine::rotate(-std::f64::consts::FRAC_PI_2) } else { Affine::IDENTITY };
        let mut combined = BezPath::new();
        for g in &run.glyphs {
                self.cx.note(SkipKind::GlyphsCut, who);
                break;
            }
            let Some(outline) = self.caches.outline(&run.face, g.gid) else {
                continue;
            };
            // A glyph is its outline scaled by size over units per em (x also by `x_scale`), sheared for a made-up slant, turned a quarter
            // clockwise about its origin when it lies on its side in vertical text, and moved to its point; its y is already up
            // (`laid.rs`).
            let shear = Affine::new([1.0, 0.0, run.slant, 1.0, 0.0, 0.0]);
            let place = Affine::translate((g.x, g.y)) * lying * shear * Affine::scale_non_uniform(scale * run.x_scale, scale);
            combined.extend((place * (*outline).clone()).elements().iter().copied());
        }
