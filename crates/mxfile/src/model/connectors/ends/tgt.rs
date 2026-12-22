impl<'a> Tgt<'a> {
    /// The outline of the shape in its own box. A group's outline is built mirrored, a shape's mirror is in [`Xf`].
        let flip = if self.group { (self.style.flag(Key::FlipH), self.style.flag(Key::FlipV)) } else { (false, false) };
        perimeter::outline(self.family, self.style, self.xf.w, self.xf.h, flip)
    }
