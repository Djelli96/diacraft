use super::*;

/// The ten bevels the pane offers each draw the profile of their own type, no two alike, and No Bevel draws none.
#[test]
fn each_bevel_tile_draws_the_profile_of_its_type_and_no_two_are_alike() {
    let words = ["round", "relaxed_inset", "cross", "slant", "angle", "soft_round", "convex", "divot", "riblet", "hard_edge"];
    let drawn: Vec<Vec<(f32, f32)>> = words.iter().map(|word| bevel_edge(word).expect("a profile")).collect();
    for (i, own) in drawn.iter().enumerate() {
        let number = i64::from(bevel_type(words[i]).expect("a number"));
        let table: Vec<(f32, f32)> = table::profile(number).expect("the table's").into_iter().map(|(a, u)| (a as f32, u as f32)).collect();
        assert_eq!(own, &table, "{}", words[i]);
        assert!(drawn.iter().skip(i + 1).all(|other| other != own), "{} is drawn as another type is", words[i]);
    }
    assert!(bevel_edge("none").is_none() && bevel_edge("no such bevel").is_none());
}
