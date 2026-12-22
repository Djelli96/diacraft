            Align::from_word(word)
                .ok_or_else(|| bad(cmd, format!("`align` must be left, center, right, justify or distributed; not `{}`", shown(word))))?,
            Case::from_word(word)
                .ok_or_else(|| bad(cmd, format!("`case` must be normal, all_caps, initial_caps or small_caps; not `{}`", shown(word))))?,
            Position::from_word(word)
                .ok_or_else(|| bad(cmd, format!("`position` must be normal, superscript or subscript; not `{}`", shown(word))))?,
            diacraft_doc::lang::parse(word.trim())
                .map_err(|problem| bad(cmd, format!("`language` must be a language tag such as en-US: {problem}; not `{}`", shown(word))))?
                .to_string(),
