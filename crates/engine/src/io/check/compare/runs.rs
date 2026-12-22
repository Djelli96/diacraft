        let mut wanted_elements = wanted.iter().filter(|r| r.element.is_some()).peekable();
        let mut found_elements = found.iter().filter(|r| r.element.is_some()).peekable();
            if is_link(r) {
                said.links = said.links.saturating_add(1);
            } else {
                said.why = Some("its runs");
            }
        };
        loop {
            match (wanted_elements.peek().copied(), found_elements.peek().copied()) {
                (None, None) => break,
                (Some(run), None) => {
                    wanted_elements.next();
                }
                (None, Some(_)) => {
                    said.why = Some("its runs");
                    found_elements.next();
                }
                (Some(run), Some(other)) => match place(run).cmp(&place(other)) {
                    std::cmp::Ordering::Equal => {
                        if self.held_lost_text(&run.style.held, &other.style.held) {
                            said.why = Some("a held value of a run's style");
                        }
                        wanted_elements.next();
                        found_elements.next();
                    }
                    std::cmp::Ordering::Less => {
                        wanted_elements.next();
                    }
                    std::cmp::Ordering::Greater => {
                        said.why = Some("its runs");
                        found_elements.next();
                    }
                },
            }
        }
        let (wanted_held, found_held) = (plain_runs_that_hold_values(wanted), plain_runs_that_hold_values(found));
        if wanted_held.is_empty() {
        }
        let mut places: Vec<u32> = wanted_held.iter().chain(found_held.iter()).flat_map(|r| [r.from, r.to]).collect();
        places.sort_unstable();
        places.dedup();
        let (mut next_wanted, mut next_found) = (wanted_held.iter().peekable(), found_held.iter().peekable());
        for pair in places.windows(2) {
            let &[from, to] = pair else { continue };
            for (next, over) in [(&mut next_wanted, &mut wanted_over), (&mut next_found, &mut found_over)] {
                while let Some(run) = next.next_if(|r| r.from <= from) {
                    over.push(run);
                }
                over.retain(|r| r.to >= to);
            }
            // **Charged before the lists are made and before they are compared**: the runs that cover the stretch, the values they hold, and each value of the drawing's against each of the file's
            // (the comparison of a value is a step, as `held_lost_text`'s is), so that a paragraph of many stretches that each hold many values stops the walk at the budget, in words.
            let (many_before, many_after) = (held_in(&wanted_over), held_in(&found_over));
            self.step(
                many_before
                    .saturating_mul(many_after.max(1))
                    .saturating_add(many_before)
                    .saturating_add(many_after)
                    .saturating_add(wanted_over.len())
                    .saturating_add(found_over.len())
                    .saturating_add(1),
            )?;
            let (before, after): (Vec<_>, Vec<_>) = (
                wanted_over.iter().flat_map(|r| r.style.held.iter()).collect::<Vec<_>>(),
                found_over.iter().flat_map(|r| r.style.held.iter()).collect::<Vec<_>>(),
            );
            if before.iter().any(|w| !after.iter().any(|f| f.group == w.group && f.attrs == w.attrs && f.kept == w.kept)) {
                said.why = Some("a held value of a run's style");
                break;
            }
        }
