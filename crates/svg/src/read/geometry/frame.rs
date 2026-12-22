/// What an element's lengths are measured against: the viewport and the letter size.
#[derive(Clone, Copy)]
    pub width: f64,
    pub height: f64,
    pub font_size: f64,
}

impl Frame {
        Measure { percent_of: self.width, font_size: self.font_size }
    }

        Measure { percent_of: self.height, font_size: self.font_size }
    }

    /// What a radius or a line width in percent is of.
        Measure { percent_of: self.width.hypot(self.height) / std::f64::consts::SQRT_2, font_size: self.font_size }
    }
}

