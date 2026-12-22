            *count += 1;
        }
    }
    let mut sum = 0usize;
    for start in &mut starts {
        sum += *start;
        *start = sum;
    }
    let head = old.iter().zip(new).take_while(|(a, b)| a.same(b)).count();
    let tail = old[head..].iter().rev().zip(new[head..].iter().rev()).take_while(|(a, b)| a.same(b)).count();
    for k in 0..head {
        out.push(Step::Keep { old: k, new: k });
    }
    let mut matched: Vec<Option<usize>> = vec![None; new_mid.len()];
    let mut floor = old_mid.start;
    let mut taken: Option<usize> = None;
    for (slot, j) in new_mid.clone().enumerate() {
        *steps = steps.saturating_add(1);
        let text = new[j].chars.as_str();
        let hash = hasher.hash_one(text);
        // The first place at or after the floor that has this text: the places of one hash that have another text (a collision) are passed over, and the place taken is not
        // looked at again.
        let (from, to) = (starts.get(bucket).copied().unwrap_or(0), starts.get(bucket + 1).copied().unwrap_or(0));
        let mut at = from + places.get(from..to).unwrap_or_default().partition_point(|entry| *entry < (hash, floor));
        let found = loop {
            let Some(&(held, k)) = places.get(at) else { break None };
            *looked = looked.saturating_add(1);
            if held != hash {
                break None;
            }
            if taken != Some(k) && old[k].chars == text {
                break Some(k);
            }
            at += 1;
        };
        if let Some(k) = found
            && old[k].same(&new[j])
        {
            matched[slot] = Some(k);
            floor = k;
            taken = Some(k);
        }
    }
    let (mut o, mut n) = (old_from, new_from);
    while o < until_old && n < new_to {
        out.push(Step::Edit { old: o, new: n });
        o += 1;
        n += 1;
    }
    while o < until_old {
        out.push(Step::Remove { old: o });
        o += 1;
    }
    while n < new_to {
        out.push(Step::Insert { new: n });
        n += 1;
    }
}
