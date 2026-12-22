
/// A list item being built: its marker's line, its pieces, and the items under it.
        let first = parser.clean(line, text);
        Build { pieces: vec![(line, first)], sub_ordered: None, subs: Vec::new() }
    }
}

