    let Some(n) = optional_whole(p, key, cmd)? else { return Ok(None) };
    match u8::try_from(n) {
        Ok(n) if u32::from(n) <= most => Ok(Some(n)),
        _ => Err(bad(cmd, format!("`{key}` must be a whole number from 0 to {most}"))),
    }
}

    match optional_number(p, key, cmd)? {
        Some(n) if (0.0..=100.0).contains(&n) => Ok(Some(n)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be from 0 to 100 percent"))),
        None => Ok(None),
    }
}

/// The fill pattern, a whole number from 1 to 24: the solid fill, and the hatches and stipples (the gradients 25 to 40 are `shape.gradient`'s).
    let Some(n) = optional_whole(p, "fill_pattern", cmd)? else { return Ok(None) };
    match u8::try_from(n) {
        Ok(n) if (1..=24).contains(&n) => Ok(Some(n)),
        _ => Err(bad(cmd, "`fill_pattern` must be a whole number from 1 (solid) to 24; the gradients are set with shape.gradient")),
    }
}

/// The number of the word `p` gives for `key` in `words` (the place in the list), if it gives one.
    let Some(word) = optional_text(p, key, cmd)? else { return Ok(None) };
    words
        .iter()
        .position(|w| w.eq_ignore_ascii_case(word))
        .and_then(|at| u8::try_from(at).ok())
        .map(Some)
        .ok_or_else(|| bad(cmd, format!("`{key}` must be {list}; not `{}`", shown(word))))
}

/// A paint: `none`, a colour as `#RRGGBB`, a colour of the page's theme (`theme:accent2:40`), or `default`.
    match optional_text(p, key, cmd)? {
        Some(text) => parse_paint(text, key, true).map(Some).map_err(|problem| problem.into_engine(cmd)),
        None => Ok(None),
    }
}

/// The colour of text: `#RRGGBB`, a colour of the page's theme, or `default`.
    match optional_text(p, key, cmd)? {
        Some(text) => TextPaint::parse(text).map(Some).map_err(|problem| problem.into_engine(cmd)),
        None => Ok(None),
    }
}

/// The design the id `p` gives for `key`, if it gives one, as `find` knows it.
    let Some(id) = optional_text(p, key, cmd)? else { return Ok(None) };
    find(id).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be the id of a {what} that shape.line_styles lists; not `{}`", shown(id))))
}

/// The pattern master `p` names for `key` (`kind` `fill` or `line`): the id or the name of a built-in master its family declares as that kind of pattern, as the master's id.
/// Anything else is refused in words, before anything changes.
    let Some(given) = p.get(key) else { return Ok(None) };
    let text = given.as_str().ok_or_else(|| bad(cmd, format!("`{key}` must be the id or the name of a {kind} pattern master (see stencil.list)")))?;
    let spec =
        crate::stencil::find_master(text).ok_or_else(|| bad(cmd, format!("`{key}`: no built-in master `{}` (see stencil.list)", shown(text))))?;
    match spec.pattern() {
        Some(pattern) if pattern.word() == kind => Ok(Some(spec.id.to_owned())),
        _ => Err(bad(cmd, format!("`{key}`: `{}` is no {kind} pattern master (see stencil.list, whose pattern masters say so)", shown(text)))),
    }
}

