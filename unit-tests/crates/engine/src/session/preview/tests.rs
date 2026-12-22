    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

