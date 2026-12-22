        Page { connects: Vec::new(), grids: HashMap::new(), groups: HashMap::new(), tied: 0, bounds }
    }

        self.bounds.turned(Rect { x: centre.x - width * 0.5, y: centre.y - height * 0.5, width, height }, rotation);
    }

    /// The rows the reader adds to the shape of cell `index`, in the order of their `IX`.
        self.grids.remove(&index).map(|g| g.added).unwrap_or_default()
    }
}

