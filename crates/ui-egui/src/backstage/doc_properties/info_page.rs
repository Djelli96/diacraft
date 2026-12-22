/// The Info page: the summary fields as the drawing has them and as they are typed.
#[derive(Debug, Default)]
    /// An Escape ended the edit of a field, or closed the dialog, in this frame: it is not the File view's, which does not close for it.
    pub(crate) escaped: bool,
}

impl InfoPage {
        let word = |key: &str| read.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
        self.loaded = SUMMARY.map(|(key, _)| word(key));
        self.fields = self.loaded.clone();
        self.readonly = SUMMARY.map(|(key, _)| read["readonly"].as_array().is_some_and(|fields| fields.iter().any(|field| field == key)));
        self.custom_total = read["custom_total"].as_u64().unwrap_or(0);
        self.read_at = Some(at);
    }

    /// Whether a field holds text that the drawing does not have yet.
        self.fields != self.loaded
    }

    /// The fields that differ from the drawing's, as the parameters of `document.set_properties`.
        let mut params = Map::new();
        for ((key, _), (now, was)) in SUMMARY.iter().zip(self.fields.iter().zip(&self.loaded)) {
            if now != was {
                params.insert((*key).to_owned(), json!(now));
            }
        }
        Value::Object(params)
    }
}

