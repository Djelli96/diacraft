        let mut differing = 0usize;
        let mut first: Option<usize> = None;
        let wanted = paragraphs(before);
        let found = after.map(paragraphs).unwrap_or_default();
        for (at, paragraph) in wanted.iter().enumerate() {
            if found.get(at) != Some(paragraph) {
                differing += 1;
                first.get_or_insert(at);
            }
        }
        self.count(Class::Text, u64::try_from(differing).unwrap_or(u64::MAX), || {
            let at = first.unwrap_or(0);
            format!("the paragraph {at} {:?} is {:?} in the file", wanted.get(at).map(|p| cut(p)), found.get(at).map(|p| cut(p)))
        });
        let found = after.map(sized_in_text).unwrap_or_default();
        let wanted_list = sized_in_text(before);
        let walked = found.iter().chain(wanted_list.iter()).map(|(_, cost)| *cost).fold(0usize, usize::saturating_add);
        self.step(walked)?;
        let mut next = 0usize;
        for (wanted, cost) in wanted_list {
            let mut at = next;
            let mut hit = None;
            while let Some((have, have_cost)) = found.get(at) {
                self.step(cost.min(*have_cost).max(1))?;
                if **have == *wanted {
                    hit = Some(at);
                    break;
                }
                at += 1;
            }
            match hit {
                Some(at) => next = at.saturating_add(1),
                None => {
                    let class = if shows_picture(wanted) { Class::Pictures } else { Class::KeptData };
                    self.count(class, 1, || {
                        "an element the text held where it stands (a mark, or an object anchored as a character) is not in the file's text".to_owned()
                    });
                }
            }
        }
