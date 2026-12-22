
/// The most bytes a list of attributes or a name has to be shared by the pointer behind it.

/// What shapes share, in both parts: sections that are the same for many shapes, and each picture part's bytes.
#[derive(Default)]
pub(crate) struct Shared {
    /// Each picture part a frame has named, by its name: its media, made once and shared by every frame that names it, or `None` when it
    /// did not fit the media budget (the budget only shrinks, so a later frame would not fit it either).
    /// Short lists of attributes that a held value repeats (a layer's name on every shape), by their text: one list behind a pointer for every shape that holds it.
    attr_lists: HashMap<String, RawAttrs>,
    /// The names of the automatic styles shapes named, shared.
    style_names: HashMap<String, Arc<str>>,
    /// Short kept elements of a plain shape's outline, by their text, shared.
    kept_lists: HashMap<String, Passthrough>,
}

/// The size of a shape's frame and the units of its `Width` and `Height`: the key its connection rows are shared by.
type SizeKey = (u64, u64, Option<&'static str>, Option<&'static str>);
        &self.attr_lists
    }

    /// Keeps an interned list, while there is room for it (the most [`MOST_SHARED`]).
        if self.attr_lists.len() < MOST_SHARED {
            self.attr_lists.insert(key, list.clone());
        }
    }

        if self.kept_lists.len() < MOST_SHARED {
            self.kept_lists.insert(key, list.clone());
        }
    }

        if self.style_names.len() < MOST_SHARED && name.len() <= MOST_INTERNED_BYTES {
            self.style_names.insert(name.to_string(), Arc::clone(name));
        }
    }
}

impl Shared {
    /// The stand-ins met, taken out.
        std::mem::take(&mut self.stand_ins)
    }

    /// The names of the package entries a frame's picture was made of: the entries the model holds as pictures, and so not as parts of the package.
        self.pictures.iter().filter(|(_, made)| made.is_some()).map(|(name, _)| name.as_str())
    }
}
