        let settings = RenderSettings { num_threads: 0, ..RenderSettings::default() };
        let ctx = RenderContext::new_with(width, height, settings);
        let mut surface = Surface { ctx, to_px: view, origin, width, height };
        surface.through(view);
        surface
    }

    /// Draws through `view` (paper inches to the frame's pixels) from now on.
        self.to_px = Affine::translate((-f64::from(self.origin.0), -f64::from(self.origin.1))) * view;
        self.ctx.set_transform(self.to_px);
    }

        let mut target = Pixmap::new(self.width, self.height);
        let mut resources = Resources::new();
        self.ctx.flush();
        self.ctx.render(&mut target, &mut resources);
        target
    }
}

