/// The steps of a frame, in drawing order, and the surface they were made for.
pub struct Recording {
    pub width: u16,
    pub height: u16,
    pub to_px: Affine,
    pub nodes: Vec<Node>,
}

impl Recording {
    /// The farthest any blur in the recording reaches past what it blurs, in pixels (0 when it has none): the margin a part of the picture
    /// needs around it to see the same blur as the whole does.
    pub(crate) fn blur_reach(&self) -> f64 {
        fn reach(nodes: &[Node], most: &mut f64) {
            for node in nodes {
                match &node.op {
                    Op::Clip { inner, .. } | Op::Transform { inner, .. } => reach(inner, most),
                    Op::Blur { inner, .. } => {
                        }
                        reach(inner, most);
                    }
                    _ => {}
                }
            }
        }
        let mut most = 0.0;
        reach(&self.nodes, &mut most);
        most
    }

    /// The boxes of the blurs in the recording, in pixels: each is the layer a blur makes (the box of what it blurs and its reach), before the
    /// layer is cut to a context.
    pub(crate) fn blur_boxes(&self) -> Vec<Rect> {
        fn collect(nodes: &[Node], out: &mut Vec<Rect>) {
            for node in nodes {
                match &node.op {
                    Op::Clip { inner, .. } | Op::Transform { inner, .. } => collect(inner, out),
                    Op::Blur { .. } => out.push(node.bbox),
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        collect(&self.nodes, &mut out);
        out
    }

            for node in nodes {
                // What is drawn whole with a blur or a layer is drawn by every band that meets that one.
                let met = held.unwrap_or(node.bbox);
                match &node.op {
                    Op::Clip { inner, .. } => collect(inner, to_px, size, held, out),
                    Op::Transform { transform, inner } => collect(inner, to_px * *transform, size, held, out),
                    Op::Blur { inner, .. } => collect(inner, to_px, size, Some(met), out),
                    Op::Masked { layer, mask, content } => {
                        collect(mask, to_px, size, Some(met), out);
                        collect(content, to_px, size, Some(met), out);
                    }
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        collect(&self.nodes, self.to_px, (f64::from(self.width), f64::from(self.height)), None, &mut out);
        out
    }
}

fn union_of(nodes: &[Node]) -> Option<Rect> {
    nodes.iter().map(|n| n.bbox).reduce(|a, b| a.union(b))
}

