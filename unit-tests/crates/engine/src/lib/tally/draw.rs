    CONNECT_ROWS_READ.with(|c| c.set(c.get().saturating_add(1)));
}

