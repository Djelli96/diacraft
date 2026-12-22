    /// The part's name.
    pub name: String,
    pub tree: Tree,
    pub changed: bool,
}

/// One relationship row as it is written.
#[derive(Clone, Debug)]
    pub id: String,
    pub ty: String,
    pub target: String,
    pub external: bool,
}

impl RelsTree {
    /// A relationships part with no rows.
        let root = element("Relationships", vec![("xmlns".to_owned(), NS_RELS.to_owned())], Vec::new());
        RelsTree { name: name.to_owned(), tree: Tree::new(root), changed: false }
    }

        let tree = Tree::parse(name, bytes)?;
        if !tree.root.is("Relationships") {
            return Err(WriteError::Mismatch("a relationships part has another root"));
        }
        Ok(RelsTree { name: name.to_owned(), tree, changed: false })
    }

    /// The rows, in order.
        self.tree
            .root
            .children_named("Relationship")
            .filter_map(|r| {
                Some(RelRow {
                    id: r.attr("Id")?.to_owned(),
                    ty: r.attr("Type")?.to_owned(),
                    target: r.attr("Target")?.to_owned(),
                    external: r.attr("TargetMode").is_some_and(|m| m.eq_ignore_ascii_case("External")),
                })
            })
            .collect()
    }

    /// The first unused `rId` and a number: `rId1` if it is free.
        self.next_ids(1).into_iter().next().unwrap_or_default()
    }

    /// The `count` first unused `rId`s, in order, as `count` calls of [`RelsTree::next_id`] with each id added before the next would give them:
    /// the ids in use are collected **once**, and the numbers are walked once, so the work is the rows there and the ids made. (A call for each
    /// of many new rows collects the set again each time, which is the square of their number.) Fewer than `count` come back only if the
    /// numbers run out.
        let mut walk = self.id_walk();
        let mut ids = Vec::new();
        while ids.len() < count {
            let Some(id) = walk.next() else { break };
            ids.push(id);
        }
        ids
    }

    /// The ids in use, collected once, for a caller that takes them one at a time between other work (the pages and masters an edit adds, each
    /// of which asks for its id as the index is patched): each [`IdWalk::next`] is the least id free now, and the walk goes up the numbers once
    /// however many it hands out. The walk knows the ids it handed out; a row added by anyone else after it was made is not known to it.
        let used: HashSet<String> = self.tree.root.children_named("Relationship").filter_map(|r| r.attr("Id")).map(str::to_owned).collect();
        crate::work::id_scan(used.len());
        IdWalk { used, n: 0 }
    }

    /// Adds a row after the others.
        self.add_row(&RelRow { id: id.to_owned(), ty: ty.to_owned(), target: target.to_owned(), external: false });
    }

    /// Adds a row after the others, with its `TargetMode` when it leads outside the package.
        let mut attrs = vec![("Id".to_owned(), row.id.clone()), ("Type".to_owned(), row.ty.clone()), ("Target".to_owned(), row.target.clone())];
        if row.external {
            attrs.push(("TargetMode".to_owned(), "External".to_owned()));
        }
        let mut row = element("Relationship", attrs, Vec::new());
        self.tree.root.children.push(Node::El(row));
        self.changed = true;
    }

    /// Takes out every row whose `Id` is in `ids`, and the white space before each, in **one pass** (a package may have tens of thousands of rows,
    /// and `remove` once for each would be quadratic). Returns how many rows went.
        let children = std::mem::take(&mut self.tree.root.children);
        crate::work::rels(children.len());
        let mut out: Vec<Node> = Vec::with_capacity(children.len());
        let mut removed = 0usize;
        for node in children {
            let goes = matches!(&node, Node::El(e) if e.is("Relationship") && e.attr("Id").is_some_and(|id| ids.contains(id)));
            if goes {
                removed += 1;
                if matches!(out.last(), Some(Node::Text(t)) if crate::passthrough::is_blank(t)) {
                    out.pop();
                }
            } else {
                out.push(node);
            }
        }
        self.tree.root.children = out;
        self.changed |= removed > 0;
        removed
    }

    /// Takes out the first row with this `Id`, and the white space before it.
        let Some(at) = self.tree.root.children.iter().position(|n| matches!(n, Node::El(e) if e.is("Relationship") && e.attr("Id") == Some(id)))
        else {
            return false;
        };
        self.tree.root.children.remove(at);
        if at > 0 && matches!(self.tree.root.children.get(at - 1), Some(Node::Text(t)) if crate::passthrough::is_blank(t)) {
            self.tree.root.children.remove(at - 1);
        }
        self.changed = true;
        true
    }
}

