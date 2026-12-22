    // A window of no length is a panic of `windows`: the empty word is in every text.
    needle.is_empty() || text.as_bytes().windows(needle.len()).any(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
}

    let squeezed: String = formula.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_lowercase();
    let of = of.to_ascii_lowercase();
    squeezed == format!("{of}*0.5") || squeezed == format!("0.5*{of}")
}
