    size_of_val(&STENCILS)
        + STENCILS.iter().map(|id| id.len()).sum::<usize>()
        + size_of_val(&LIVE)
        + LIVE.iter().map(|(id, _, f)| id.len() + f.len()).sum::<usize>()
}

