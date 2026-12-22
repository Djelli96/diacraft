const MAX_PAGE_VERTICES: usize = 1_000_000;
/// The bytes a vertex of a constructor takes at most, and the most bytes of constructors a page's reading looks at: a constructor that is longer than the vertices that are left could be
/// (a hostile cell, of a million points) is not looked at, so what it costs is a look at its length.
        Polylines { vertices: Cell::new(MAX_PAGE_VERTICES), bytes: Cell::new(MAX_PAGE_CONSTRUCTOR_BYTES) }
    }

    /// The constructor `text` of a shape that may still read `shape` vertices, which are taken from the shape and from the page. `None` (the row is a straight piece) for a text that is no
    /// constructor and for one past what the shape or the page has left. **The vertices are counted before they are read**.
        let most = (*shape).min(self.vertices.get());
        if text.len() > most.saturating_add(1).saturating_mul(VERTEX_BYTES) || text.len() > self.bytes.get() {
            return None;
        }
        self.bytes.set(self.bytes.get().saturating_sub(text.len()));
        // The arguments are the two types and a pair for each vertex.
        if text.bytes().filter(|&b| b == b',').count().saturating_sub(1) / 2 > most {
            return None;
        }
        let polyline = Polyline::from_text(text).ok().filter(|p| p.points.len() <= most)?;
        *shape = shape.saturating_sub(polyline.points.len());
        self.vertices.set(self.vertices.get().saturating_sub(polyline.points.len()));
        Some(polyline)
    }
}

