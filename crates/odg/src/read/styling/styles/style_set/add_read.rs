    for child in el.elements() {
        r.saw_element();
        let mark = names.enter(child);
        match names.element(child) {
            (Ns::Style, "graphic-properties") => {
                for inner in child.elements() {
                    r.saw_element();
                    let inner_mark = names.enter(inner);
                    if names.is(inner, Ns::Style, "tab-stops") {
                        // The last list written is the style's; it is shared below, once the style is read, so a list written over
                        // is let go and not kept in the reader's table.
                        // What the tab cells (a position and an alignment) do not say of them (a leader, a character, a stop that does not read) stays with an automatic
                        // paragraph style, as the element; a style sheet's and a graphic style's are held whole as a held value (`held.rs`).
                        }
                    }
                    names.leave(inner_mark);
                }
            }
            (Ns::Style, "text-properties") => {
    }
    // An automatic **graphic** style's paragraph and text properties are the formatting of a text no run or paragraph style states: the cells read them, and the style
    // keeps each attribute the cells read too, so that a writer says it again in the style the shape names.
    r.take_items(cost)?;
    r.take_bytes(bytes)?;
    // The stops are shared with an equal list of an earlier style, once charged (`Reader::shared_tabs`).
            Family::Graphic => "graphic",
            Family::Paragraph => "paragraph",
            Family::Text => "text",
        };
    let key = (family, style.name.clone());
    let map = if default {
        })
    };
    if let Some(map) = map {
        // No two styles of one family share a name in a container; a second is kept and the first is the one found.
        match map.entry(key) {
            std::collections::hash_map::Entry::Occupied(_) => {
                // An automatic style that repeats a name is found by no reference: it is held whole once the part is read.
                if automatic {
                    r.take_items(1)?;
                }
                // One warning for each name that a container holds twice, naming it.
                if r.first_repeated(&style.name) {
                    r.warn("style_name_repeated", || {
                        format!(
                            "two styles of one family have the name \"{}\"; the first is used",
                        )
                    });
                }
            }
            std::collections::hash_map::Entry::Vacant(slot) => {
                slot.insert(at);
            }
        }
    }
