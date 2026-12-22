            TextPart::Chars(s) => s.to_string(),
            TextPart::Fld { text, .. } => text.to_string(),
            _ => String::new(),
        })
        .collect()
}

