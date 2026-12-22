
/// What the shapes of a master make of the instances of it.
    /// The kind of an instance: the master shape's when the master holds one shape, else a group.
    pub kind: ShapeType,
    /// The shapes the members stand for, as a list: the master shape's members, or the master's shapes. Empty when the master has more shapes than an instance lists.
    pub source: ShapeList,
    /// The shape the instance itself stands for, when the master holds one shape.
    pub top: Option<u32>,
}

impl Layout {
    /// What instances of a master that holds `shapes` are. A master with more shapes than [`MAX_LISTED_MEMBERS`] is listed with no member, as a drop of it is.
        let live: Vec<&Arc<Shape>> = shapes.iter().filter(|s| !s.del).collect();
        match live.as_slice() {
            [one] => {
                let listed = count(&one.children, MAX_LISTED_MEMBERS) <= MAX_LISTED_MEMBERS;
                Layout { kind: one.kind.clone(), source: if listed { one.children.clone() } else { ShapeList::new() }, top: Some(one.id) }
            }
            _ => {
                let listed = count(shapes, MAX_LISTED_MEMBERS) <= MAX_LISTED_MEMBERS;
                Layout { kind: ShapeType::Group, source: if listed { shapes.clone() } else { ShapeList::new() }, top: None }
            }
        }
    }
}

