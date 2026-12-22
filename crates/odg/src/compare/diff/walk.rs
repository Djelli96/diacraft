    // Children equal to one on the other side, matched in order by digest.
    let mut by_digest: HashMap<u128, VecDeque<usize>> = HashMap::new();
    for y in mb.clone() {
    let mut matched: Vec<(usize, usize)> = Vec::new();
    for x in ma.clone() {
            matched.push((x, y));
            if let Some(slot) = partner_a.get_mut(x) {
                *slot = Some(y);
            }
            if let Some(slot) = taken_b.get_mut(y) {
                *slot = true;
            }
        }
    }
    for (k, &(x, y)) in matched.iter().enumerate() {
        if kept.get(k).copied().unwrap_or(false) {
            continue;
        }
    // The rest matched by name, in order.
    let mut by_name: HashMap<&str, VecDeque<usize>> = HashMap::new();
    for y in mb.clone() {
            by_name.entry(el.name.as_str()).or_default().push_back(y);
        }
    }
    let mut pushed = Vec::new();
    for x in ma.clone() {
        match by_name.get_mut(name).and_then(VecDeque::pop_front) {
            Some(y) => {
                let change = ElementChange {
                    path,
                    label,
                    attributes: Vec::new(),
                    attribute_labels: Vec::new(),
                    attribute_count: 0,
                    reordered: false,
                    text: true,
                };
