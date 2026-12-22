//! The package-level trees a save edits: a part's tree with what surrounds its root, relationships and content types.
//!
//! A relationships part is edited as a tree: a row this crate does not touch stays as it is, with the attributes and the
//! order it had, an `Id` is never renumbered, and a row for no part is kept. Only the rows an edit adds or takes out change. The content types stream
//! is edited at its rows too, and keeps the bytes of the rows it does not touch (`types.rs`).

}

/// The folder of a part name, with its trailing slash: `/visio/pages/pages.xml` is `/visio/pages/`.
    part.rfind('/').map_or("/", |i| part.get(..=i).unwrap_or("/"))
}

/// The `Target` that reaches `target` from the part `source`, relative to `source`'s folder: `../masters/master1.xml`.
pub(crate) fn relative_target(source: &str, target: &str) -> String {
    let from: Vec<&str> = folder_of(source).split('/').filter(|s| !s.is_empty()).collect();
    let to: Vec<&str> = target.split('/').filter(|s| !s.is_empty()).collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a.eq_ignore_ascii_case(b)).count().min(to.len().saturating_sub(1));
    let mut out = String::new();
    for _ in common..from.len() {
        out.push_str("../");
    }
    out.push_str(&to.get(common..).unwrap_or_default().join("/"));
    out
}

// -------------------------------------------------------------------------------------------------------------- relationships

