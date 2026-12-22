            .try_reserve(el.children.len().saturating_add(1))
            .map_err(|_| WriteError::Limit { what: "memory for DiaCraft's extension", max: 0 })?;
