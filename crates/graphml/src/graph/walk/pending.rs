
/// An edge whose ends are still the names of its nodes: every node of the graph may come after it.
        let end = End { node: 0, names_port: false };
        let edge = Edge { source: end, target: end, is_directed: directed.unwrap_or(usual), look: None, label: None, values: Vec::new() };
        Pending { ends: ends.map(|(node, port)| (node.unwrap_or_default(), port)), id: id.unwrap_or_default(), edge }
    }

    /// What the edge is called in a note: its id, else its two nodes.
        if self.id.is_empty() { format!("{}->{}", self.ends[0].0, self.ends[1].0) } else { self.id.to_owned() }
    }
