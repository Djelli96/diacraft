/// A file as it was read from where it is.
pub(crate) struct File {
    /// The path a data set records.
    pub path: String,
    /// The file's name for a message, escaped; `file` when there is none.
    pub shown: String,
    /// The file's name without its extension.
        let named = Path::new(name);
        let extension = named.extension().and_then(|e| e.to_str()).unwrap_or_default();
        File {
            path,
            shown: if name.is_empty() { "file".to_owned() } else { shown(name) },
            stem: named.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_owned(),
            tab_separated: extension.eq_ignore_ascii_case("tsv"),
            bytes,
        }
    }
}

