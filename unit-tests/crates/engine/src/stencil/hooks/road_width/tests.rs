    &WIDTH_HANDLES
}

/// The bytes the roads' hook data takes in the program.
    size_of_val(&WIDTH_HANDLES) + WIDTH_HANDLES.iter().map(|(id, ..)| id.len()).sum::<usize>()
}

