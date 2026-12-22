
/// The elements of a shape the reader makes the title and the description of: the first plain one of each kind.
/// Where an element of the title or the description stands in the part: where its unit starts, where it ends, and the bytes between its tags.
type Place = (usize, usize, (usize, usize));
        let find = |desc: bool| {
            kids.iter().find_map(|k| match k {
                Kid::Alt { desc: d, plain: true, lead, end, content } if *d == desc => Some((*lead, *end, *content)),
                _ => None,
            })
        };
        Found { title: find(false), description: find(true) }
    }

