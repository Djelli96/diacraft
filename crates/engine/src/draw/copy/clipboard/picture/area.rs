
/// A part of the paper a picture covers: whole pixels for shapes, the page for a page.
#[derive(Clone, Copy, Debug)]
}

impl Area {
    /// The layout of the area at `units` to the inch.
        let to_px = Affine::new([units, 0.0, 0.0, -units, -self.left * units, self.top * units]);
        PageLayout { to_px, width: (self.right - self.left) * units, height: (self.top - self.bottom) * units }
    }

    /// The size in whole pixels of a bitmap of the area.
        (((self.right - self.left) * PICTURE_PPI - 1.0e-6).ceil().max(1.0), ((self.top - self.bottom) * PICTURE_PPI - 1.0e-6).ceil().max(1.0))
    }
}

