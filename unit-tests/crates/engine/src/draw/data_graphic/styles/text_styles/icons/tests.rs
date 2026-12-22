use super::*;

const ALL: [Icon; 13] = [
    Icon::Mobile,
    Icon::Email,
    Icon::Phone,
    Icon::Pin,
    Icon::Dollar,
    Icon::Euro,
    Icon::Date,
    Icon::Currency,
    Icon::Clock,
    Icon::Dot,
    Icon::Square,
    Icon::Diamond,
    Icon::Star,
];

#[test]
fn every_picture_draws_inside_its_square_under_names_of_its_own() {
    for icon in ALL {
        let drawn = parts(icon, (3.0, 5.0), 20.0);
        assert!(!drawn.is_empty(), "{icon:?}");
        let mut names: Vec<&str> = drawn.iter().map(|p| p.name.as_str()).collect();
        names.dedup();
        assert_eq!(names.len(), drawn.len(), "{icon:?}");
        for part in &drawn {
            let (left, top, width, height) = part.frame;
            assert!(width > 0.0 && height > 0.0, "{icon:?} {}", part.name);
            assert!(left >= 3.0 - 1e-9 && top >= 5.0 - 1e-9 && left + width <= 23.0 + 1e-9 && top + height <= 25.0 + 1e-9, "{icon:?}");
        }
    }
}
