
/// The ends on connectors of one page that wait to be placed, and the connectors they are placed on. A connector is named here by its place in the walk's list.
#[derive(Default)]
    /// How many ends of each connector that ends on one still wait.
    waiting: HashMap<usize, u8>,
    /// The ends on each connector that is named, in drawing order: the connector that has the end, and which end.
    ends: HashMap<usize, Vec<(usize, Which)>>,
    /// The connectors that are made and have ends to be placed on them.
    targets: HashMap<usize, Target>,
}

impl Rounds {
    /// The ends of the page's connectors (`connectors`, in drawing order) that name another of them. An end that names a connector that is not made (one below a connector) waits for
    /// nothing, and is free. Nothing is held for a page whose connectors end on no connector.
        let named = |cid: CellId| {
            let links = graph.cell(cid).map_or([Link::None, Link::None], |c| [c.source, c.target]);
            links.map(|link| match link {
                Link::Cell(t) if graph.cell(t).is_some_and(|c| c.role == Role::Connector) => Some(t),
                _ => None,
            })
        };
        let mut out = Rounds::default();
        if !connectors.iter().any(|c| named(*c).iter().any(Option::is_some)) {
            return out;
        }
        let at: HashMap<usize, usize> = connectors.iter().enumerate().map(|(pos, c)| (c.index(), pos)).collect();
        for (pos, cid) in connectors.iter().enumerate() {
            for (which, target) in [Which::Source, Which::Target].into_iter().zip(named(*cid)) {
                let Some(target) = target.and_then(|t| at.get(&t.index()).copied()) else { continue };
                out.ends.entry(target).or_default().push((pos, which));
                let waiting = out.waiting.entry(pos).or_default();
                *waiting = waiting.saturating_add(1);
            }
        }
        out
    }

    /// Whether no connector of the page ends on another.
        self.waiting.is_empty() && self.ends.is_empty() && self.targets.is_empty()
    }

    /// Whether the connector `pos` has an end that waits.
        self.waiting.contains_key(&pos)
    }

    /// Whether ends wait to be placed on the connector `pos`.
        self.ends.contains_key(&pos)
    }

    /// The ends of the next round: those on the connectors `made`, in the order of the connectors that have them, the begin before the end, with the connector each is on.
        let mut out = Vec::new();
        for on in made {
            out.extend(self.ends.remove(on).unwrap_or_default().into_iter().map(|(pos, which)| (pos, which, *on)));
        }
        out.sort_unstable_by_key(|(pos, which, _)| (*pos, which.index()));
        out
    }

    /// Counts one end of the connector `pos` as placed: whether it was the last that waited.
        let Some(waiting) = self.waiting.get_mut(&pos) else { return false };
        *waiting = waiting.saturating_sub(1);
        let last = *waiting == 0;
        if last {
            self.waiting.remove(&pos);
        }
        last
    }

    /// The connectors that still wait, in drawing order: those on a loop of connectors, and those that wait for one of them.
        let mut out: Vec<usize> = self.waiting.drain().map(|(pos, _)| pos).collect();
        out.sort_unstable();
        out
    }

        self.targets.get_mut(&pos)
    }

    /// The connectors ends were placed on, in drawing order.
        let mut out: Vec<(usize, Target)> = self.targets.drain().collect();
        out.sort_unstable_by_key(|(pos, _)| *pos);
        out
    }
}

