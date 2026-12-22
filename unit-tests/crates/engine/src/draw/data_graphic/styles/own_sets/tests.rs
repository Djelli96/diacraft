use super::*;
use crate::draw::data_graphic::definition::{ItemType, rule_rows};

#[test]
fn each_set_drawn_here_has_an_icon_for_each_of_its_rules_inside_its_box() {
    for set in &SETS {
        assert!(ItemType::IconSet.styles().contains(&set.style), "{}", set.style);
        assert_eq!(set.icons.len(), rule_rows(set.style), "{}", set.style);
        for (_, figure) in set.icons {
            if let Figure::Outline(points) = figure {
                assert!(points.iter().all(|(x, y)| (0.0..=1.0).contains(x) && (0.0..=1.0).contains(y)), "{}", set.style);
            }
        }
    }
    assert!(find("Boxes").is_none());
}

#[test]
fn a_picture_of_an_icon_is_a_page_with_the_icon_on_it() {
    let doc = own_icon_page("Icon set 3", 5).unwrap();
    assert_eq!(doc.first_foreground_page().map(|p| p.shapes.len()), Some(1));
    assert!(own_icon_page("Faces", 1).is_none());
}
