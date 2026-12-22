    if let Some(asked) = asked.filter(|a| !a.is_empty()) {
        return asked.to_owned();
    }
    let own = field.filter(|f| !f.kind.is_list() && !f.format.trim().is_empty()).map(|f| f.format.clone());
    let code = field.and_then(|f| f.type_code).map(|c| c as f64);
    own.unwrap_or_else(|| fields::default_format(fields::prop_kind(code)).to_owned())
}

