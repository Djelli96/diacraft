        let (s, c) = t.sin_cos();
        (self.centre.0 + self.u.0 * c + self.v.0 * s, self.centre.1 + self.u.1 * c + self.v.1 * s)
    }

    /// The derivative of [`Self::point`] by `t`.
        let (s, c) = t.sin_cos();
        (self.v.0 * c - self.u.0 * s, self.v.1 * c - self.u.1 * s)
    }
}

