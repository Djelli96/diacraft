/// A map of space: a linear part (row by column) and a translation.
#[derive(Clone, Copy, Debug)]
        let [a, b, c] = self.m;
        plus([dot(a, p), dot(b, p), dot(c, p)], self.t)
    }

    /// The map that does `self` first and `next` after it.
        let mut m = [[0.0; 3]; 3];
        for (r, row) in m.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                *cell = (0..3).map(|k| next.m[r][k] * self.m[k][c]).sum();
            }
        }
        Map { m, t: next.apply(self.t) }
    }

    /// The map `p -> linear (p - at) + at`: the linear map `m` about the point `at`.
        let linear = Map { m, t: [0.0; 3] };
        Map { m, t: minus(at, linear.apply(at)) }
    }
}

