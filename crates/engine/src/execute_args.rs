    };
    let command_params = match params.get("params") {
        None | Some(Value::Null) => Cow::Owned(Value::Object(Map::new())),
        Some(object @ Value::Object(_)) => Cow::Borrowed(object),
        Some(_) => return Err("`engine.execute`: `params` must be an object".to_owned()),
    };
    Ok((command, command_params))
}

/// Fails on a key the method does not take, and says what it takes.
    match params.keys().find(|k| !allowed.contains(&k.as_str())) {
        None => Ok(()),
