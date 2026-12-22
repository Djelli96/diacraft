    }
}

#[test]
fn a_year_of_any_length_is_read() {
    let long = "9".repeat(100_000);
    assert!(is_w3cdtf(&long));
}
