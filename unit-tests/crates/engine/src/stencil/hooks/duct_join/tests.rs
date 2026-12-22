    size_of_val(&DUCTS) + DUCTS.iter().map(|(id, rows)| id.len() + size_of_val(*rows)).sum::<usize>()
}

