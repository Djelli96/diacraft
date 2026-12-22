    // The head and the tail the two share, in characters, found by walking both without building either as a list of characters.
    let (old_len, new_len) = (old.chars.chars().count(), new.chars.chars().count());
    let head = old.chars.chars().zip(new.chars.chars()).take_while(|(x, y)| x == y).count();
    let tail = old.chars.chars().rev().zip(new.chars.chars().rev()).take(old_len.min(new_len) - head).take_while(|(x, y)| x == y).count();
    let (from, to) = (head, old_len - tail);
    let byte_of = |s: &str, k: usize| s.char_indices().nth(k).map_or(s.len(), |(b, _)| b);
    let with = new.chars.get(byte_of(&new.chars, head)..byte_of(&new.chars, new_len - tail)).unwrap_or_default().to_owned();
    let delta = new_len as isize - old_len as isize;
    // The edit does not cross a boundary of a run, or lie at one, and the boundaries the model has now are those it had, moved by what the edit added.
    let bounds = |v: &View| -> Vec<usize> { v.runs.iter().map(|r| r.start).filter(|b| *b > 0).collect() };
    let (before, now) = (bounds(old), bounds(new));
                // A reference stands for a character in more than one byte: the characters and the bytes are not one to one.
                if *reference {
                    return None;
                }
                let before = state;
                if walk(chars, &mut state) != chars.len() {
                    return None;
                }
                // An insertion at the start of a node is at a boundary, unless the node is the paragraph's first thing: then it is the start of the
                // paragraph and nothing is before it.
                }
                char_at += chars.len();
            }
            // A field's characters are counted as they are written, which is as they read only when they hold no white space the reader collapses.
            Token::Field { chars, .. } => {
                if walk(chars, &mut state) != chars.len() {
                    return None;
                }
                char_at += chars.len();
            }
            Token::Element(space) => {
                char_at += space.len();
                state = (false, false);
            }
            Token::SpanOpen { .. } | Token::SpanClose { .. } | Token::Mark { .. } => {}
        }
    }
    if walk(head_chars, &mut now) != head_chars.len() {
        return None;
    }
    // Bytes of the characters before and after the edit inside the node.
    let at_byte = |k: usize| node.char_indices().nth(k).map_or(node.len(), |(b, _)| b);
