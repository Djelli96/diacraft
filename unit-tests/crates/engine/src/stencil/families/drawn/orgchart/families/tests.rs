use super::*;

#[test]
fn the_ids_and_names_are_one_each_and_the_board_places_run_four_to_a_row() {
    for (n, f) in FAMILIES.iter().enumerate() {
        assert_eq!((usize::from(f.row), usize::from(f.column)), (n / 4 + 1, n % 4 + 1), "{}", f.name);
        assert_eq!(f.id, f.name.to_ascii_lowercase().replace(' ', "-"));
        assert_eq!(family(f.id).map(|x| x.name), Some(f.name));
    }
    assert!(family("default").is_none());
}

#[test]
fn a_banded_fill_has_no_more_stops_than_a_gradient_holds_and_they_do_not_go_back() {
    // Ten is the most a gradient keeps; a stop at a place before the one above it would paint a band the wrong way round.
    for f in FAMILIES {
        let CardFill::Banded(_, stops) = f.fill else { continue };
        assert!((2..=10).contains(&stops.len()), "{}", f.name);
        let cards: [(f64, f64); 3] = [(84.0, 34.0), (200.0, 60.0), (34.0, 42.5)];
        for card in cards {
            let place = |s: &Stop, extent: f64| s.share + s.units / extent;
            let extent = card.0.max(card.1);
            let places: Vec<f64> = stops.iter().map(|s| place(s, extent)).collect();
            assert!(places.windows(2).all(|p| p[0] <= p[1] + 1.0e-12), "{}: {places:?} on {card:?}", f.name);
        }
    }
}
