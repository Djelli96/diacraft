/// A closed boundary: a ring of at least two nodes.
#[derive(Clone, Debug, PartialEq)]
    pub nodes: Vec<Node>,
}

impl Loop {
    /// The loop as a closed path.
        let mut path = BezPath::new();
        let Some(first) = self.nodes.first() else { return path };
        path.move_to(first.p);
        for (i, node) in self.nodes.iter().enumerate() {
            let to = self.nodes.get(i + 1).unwrap_or(first).p;
            match node.out {
                Edge::Line => path.line_to(to),
                Edge::Cubic(a, b) => path.curve_to(a, b, to),
            }
        }
        path.close_path();
        path
    }

    /// The signed area: positive for a loop that runs anticlockwise with y up.
        let n = self.nodes.len();
        let mut nodes = Vec::with_capacity(n);
        // The node at place `k` of the new ring is the old node `n - k` (mod n), and its edge goes to the old node before it, the old edge turned round.
        for k in 0..n {
            let from = (n - k) % n;
            let to = (n + n - k - 1) % n;
            let old_edge = self.nodes.get(to).map_or(Edge::Line, |node| node.out);
            let out = match old_edge {
                Edge::Line => Edge::Line,
                Edge::Cubic(a, b) => Edge::Cubic(b, a),
            };
            if let Some(node) = self.nodes.get(from) {
                nodes.push(Node { p: node.p, out });
            }
        }
        Loop { nodes }
    loops.iter().map(|ring| ring.path().bounding_box()).reduce(|a, b| a.union(b))
}

