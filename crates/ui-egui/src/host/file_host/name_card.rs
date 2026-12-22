
/// The card that asks for the name of a file, and its kind where there is a choice, when the host has no dialog of its own for it.
pub(crate) struct NameCard {
        let kind = extension_of(&request.name).and_then(|e| request.kinds.iter().position(|k| names_kind(k.extension, e))).unwrap_or(0);
        NameCard { purpose, name: request.name.clone(), request, kind, fresh: true }
    }

    /// The offered kind the name's extension names, if it names one.
        let extension = extension_of(&self.name)?;
        self.request.kinds.iter().position(|k| names_kind(k.extension, extension))
    }

    /// Chooses kind `n`: the name's extension becomes the kind's (added when the name has none of the offered kinds').
        let Some(kind) = self.request.kinds.get(n) else { return };
        let stem = match self.kind_named() {
            Some(_) => {
                let file = Path::new(&self.name).file_name().map_or_else(String::new, |s| s.to_string_lossy().into_owned());
                stem_of(&file).to_owned()
            }
            None => self.name.trim_end_matches('.').to_owned(),
        };
        self.name = format!("{stem}.{}", kind.extension);
        self.kind = n;
    }

    /// The name the card gives: as typed when its extension is one of the kinds', else with the chosen kind's added. `None` when the name is empty.
        let typed = self.name.trim();
        if typed.is_empty() || typed.chars().all(|c| c == '.') {
            return None;
        }
        if self.kind_named().is_some() {
            return Some(typed.to_owned());
        }
        let kind = self.request.kinds.get(self.kind)?;
        Some(format!("{}.{}", typed.trim_end_matches('.'), kind.extension))
    }
}

