        self.open_find_dialog(mode);
        if let Some(d) = self.ui.find.dialog.as_mut() {
            d.mode = mode;
                (d.in_text, d.in_data, d.in_name, d.in_user) = (text, data, name, user);
                d.current = None;
            }
        match action {
            Some(Action::Next) => self.find_next(),
            Some(Action::Replace) => self.replace_current(),
            Some(Action::ReplaceAll) => self.replace_all(),
            None => {}
        }
    }
    const ID: &str = "window.find";
    let bad = |msg: String| EngineError::BadParams { cmd: ID.to_owned(), msg };
    if matches!(p.get("close"), Some(Value::Bool(true))) {
    let text_of = |key: &str| -> Result<Option<String>> {
        match p.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) if s.chars().count() <= FIELD_CHARS => Ok(Some(s.clone())),
            Some(Value::String(_)) => Err(bad(format!("`{key}` must be at most {FIELD_CHARS} characters"))),
            Some(_) => Err(bad(format!("`{key}` must be text"))),
        }
    };
    let flag_of = |key: &str| -> Result<Option<bool>> {
        match p.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Bool(b)) => Ok(Some(*b)),
            Some(_) => Err(bad(format!("`{key}` must be true or false"))),
        }
    };
    let mode = match text_of("mode")? {
    };
    let scope = match text_of("scope")? {
        None => None,
        Some(word) => Some(Scope::from_name(&word).ok_or_else(|| bad("`scope` must be selection, page or all".to_owned()))?),
    };
    let places: Option<[bool; 4]> = match p.get("in") {
        None | Some(Value::Null) => None,
        Some(Value::Array(items)) => {
            let mut on = [false; 4];
            for item in items {
                match item.as_str() {
                    Some("text") => on[0] = true,
                    Some("shape_data") => on[1] = true,
                    Some("shape_name") => on[2] = true,
                    Some("user_cell") => on[3] = true,
                    _ => return Err(bad("`in` holds text, shape_data, shape_name or user_cell".to_owned())),
                }
            }
            Some(on)
        }
        Some(_) => return Err(bad("`in` must be an array of text, shape_data, shape_name or user_cell".to_owned())),
    };
    let action = match text_of("action")? {
        None => None,
        Some(word) => Some(Action::from_name(&word).ok_or_else(|| bad("`action` must be next, replace or replace_all".to_owned()))?),
    };
    let (what, with, case, whole) = (text_of("what")?, text_of("with")?, flag_of("match_case")?, flag_of("whole_words")?);
