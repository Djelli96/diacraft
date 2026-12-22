/// The positions of a page and the links between them, with the lookups a call asks of them **made once, when the chart is read** (each position by its `ID`, the links by manager and by
/// report): a lookup for each position or each link would be a pass over all of them for each.
#[derive(Clone, Debug, Default)]
pub struct Chart {
    pub positions: Vec<Position>,
    pub links: Vec<Link>,
impl Chart {
    /// How many positions are in a reporting loop or report to one: the positions that peeling off, over and over, the positions nothing reports to leaves. 0 for a chart that is a forest.
        let index = &self.place;
        let mut waiting = vec![0_usize; self.positions.len()];
        let mut reports: Vec<Vec<usize>> = vec![Vec::new(); self.positions.len()];
        for l in &self.links {
            if let (Some(&m), Some(&r)) = (index.get(&l.manager), index.get(&l.report)) {
                waiting[r] += 1;
                reports[m].push(r);
            }
        }
        let mut queue: Vec<usize> = (0..waiting.len()).filter(|&i| waiting[i] == 0).collect();
        let mut done = 0;
        while let Some(i) = queue.pop() {
            done += 1;
            for &r in &reports[i] {
                waiting[r] -= 1;
                if waiting[r] == 0 {
                    queue.push(r);
                }
            }
        }
        self.positions.len() - done
    }

    /// The position with this `ID`.
        self.place.get(&id).and_then(|i| self.positions.get(*i))
    }

    /// The links that make position `id` a manager, in the order of their connectors.
        self.of_manager.get(&id).into_iter().flatten().filter_map(|i| self.links.get(*i))
    }

    /// The links that make position `id` a report (one for a position that has a manager).
        self.of_report.get(&id).into_iter().flatten().filter_map(|i| self.links.get(*i))
    }

    /// The manager of a position (the first link that reaches it), and how many reports it has.
        (self.managers_of(id).next().map(|l| l.manager), self.of_manager.get(&id).map_or(0, Vec::len))
    }

    /// The first `limit` positions nothing reports to.
        self.positions.iter().map(|p| p.id).filter(|id| !self.of_report.contains_key(id)).take(limit).collect()
    }
}

