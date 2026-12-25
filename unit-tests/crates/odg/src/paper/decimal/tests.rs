use super::*;

fn read(text: &str) -> Decimal {
    Decimal::read(text).unwrap()
}

/// The text on paper of a number of the drawing, 1 to `scale`.
fn on_paper(text: &str, scale: u32) -> String {
    Decimal::that_makes(text.parse().unwrap(), scale, 1).unwrap().text()
}

#[test]
fn a_number_is_multiplied_with_no_loss() {
    for (text, by, over, product) in [
        ("0.07", 50, 1, 3.5),
        ("2.54", 10, 1, 25.4),
        ("-1.1", 3, 1, -3.3),
        ("1", 1, 3, 1.0 / 3.0),
        ("0.1", 11, 10, 0.11),
        ("1e3", 2, 1, 2000.0),
        ("+.5", 2, 1, 1.0),
        ("5.", 2, 1, 10.0),
        ("12345678901234567890123456789", 1, 10, 1_234_567_890_123_456_800_000_000_000.0),
        ("0.00000000000000000000000000001", 10, 1, 1e-28),
    ] {
        assert_eq!(read(text).times(by, over), Some(product), "{text} times {by} over {over}");
    }
}

#[test]
fn what_is_no_number_is_none() {
    for text in ["", "-", ".", "1,5", "a", "1e", "1e1.5", "--1", "1 2", "NaN", "inf"] {
        assert_eq!(Decimal::read(text), None, "{text}");
    }
    assert!(read("-0.000").is_zero());
}

#[test]
fn the_number_on_paper_is_the_shortest_that_gives_the_drawings_back() {
    for (text, scale, paper) in
        [("30", 10, "3"), ("85", 10, "8.5"), ("0.35", 50, "0.007"), ("-7.62", 3, "-2.54"), ("1234", 200, "6.17"), ("100", 1, "100")]
    {
        assert_eq!(on_paper(text, scale), paper, "{text} of 1 to {scale}");
    }
    // A third has no end: enough of it is written that the product is the number.
    assert_eq!(on_paper("1", 3), "0.33333333333333333");
}

#[test]
fn every_number_comes_back_from_paper() {
    let mut number = 0x9E37_79B9_7F4A_7C15_u64;
    for _ in 0..2000 {
        number = number.wrapping_mul(0xD134_2543_DE82_EF95).wrapping_add(1);
        // A number of the size of a drawing's, with all its bits in use.
        let value = (number >> 11) as f64 / 2f64.powi(43) - 100.0;
        for (drawing, paper) in [(10, 1), (50, 1), (12, 1), (11, 10), (3, 1), (7, 3), (1, 20), (2_147_483_647, 2_147_483_646)] {
            let there = Decimal::that_makes(value, drawing, paper).unwrap();
            assert_eq!(read(&there.text()).times(drawing, paper), Some(value), "{value} of {paper} to {drawing}: {}", there.text());
        }
    }
}

#[test]
fn a_number_is_written_plain_and_with_no_zero_that_says_nothing() {
    for (text, written) in
        [("2.500", "2.5"), ("0.05", "0.05"), ("-.5", "-0.5"), ("100", "100"), ("10.0", "10"), ("1e3", "1000"), ("1e-60", "1e-60"), ("2e60", "2e60")]
    {
        assert_eq!(read(text).text(), written, "{text}");
    }
    for (value, written) in [(3.5, "3.5"), (-0.1, "-0.1"), (0.0, "0"), (1e300, "1e300"), (1e-300, "1e-300"), (1e20, "100000000000000000000")] {
        assert_eq!(shown(value), written);
    }
}

#[test]
fn a_number_past_the_doubles_is_none() {
    assert_eq!(read("1e308").times(100, 1), None);
    assert_eq!(Decimal::read("1e99999999999"), None);
    assert_eq!(read("1e-400").times(1, 1), Some(0.0));
}
