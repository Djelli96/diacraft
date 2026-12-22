use super::*;

/// 0 freely, 1 as needed, 2 never, 3 on crossover; 4, 5, 6 and anything else read as 0.
#[test]
fn a_code_reads_as_its_setting_and_every_other_number_as_freely() {
    for (code, want) in [(0.0, Reroute::Freely), (1.0, Reroute::AsNeeded), (2.0, Reroute::Never), (3.0, Reroute::OnCrossover)] {
        assert_eq!(Reroute::from_code(code), want, "{code}");
        assert_eq!(Reroute::from_code(code + 0.4), want, "{code} and a rounding");
    }
    // (A number half way between two codes is no code's: it reads as freely.)
    for code in [4.0, 5.0, 6.0, 7.0, 255.0, -1.0, 1.5, 2.5, 1.0e300, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Reroute::from_code(code), Reroute::Freely, "{code}");
    }
}

#[test]
fn a_setting_goes_to_its_code_and_its_word_and_back() {
    for mode in Reroute::ALL {
        assert_eq!(Reroute::from_code(f64::from(mode.code())), mode);
        assert_eq!(Reroute::from_word(mode.word()), Some(mode));
    }
    assert_eq!(Reroute::from_word(" On-Crossover "), Some(Reroute::OnCrossover));
    assert_eq!(Reroute::from_word("AS NEEDED"), Some(Reroute::AsNeeded));
    for word in ["", "sometimes", "0", "free", "reroute freely"] {
        assert_eq!(Reroute::from_word(word), None, "{word:?}");
    }
    let codes: Vec<u8> = Reroute::ALL.iter().map(|r| r.code()).collect();
    assert_eq!(codes, [0, 1, 2, 3]);
}
