use super::mark;

/// The types, in its order, each with the mark it expects.
#[test]
fn each_type_has_the_mark_of_the_table() {
    let wanted = [
        ("standard", 5),
        ("delta", 4),
        ("white_delta", 16),
        ("diamond", 22),
        ("white_diamond", 22),
        ("plain", 3),
        ("short", 2),
        ("concave", 5),
        ("convex", 6),
        ("circle", 10),
        ("transparent_circle", 20),
        ("dash", 24),
        ("skewed_dash", 23),
        ("t_shape", 24),
        ("crows_foot_one", 24),
        ("crows_foot_one_mandatory", 25),
        ("crows_foot_many_mandatory", 28),
        ("crows_foot_one_optional", 30),
        ("crows_foot_many_optional", 29),
        ("none", 0),
    ];
    for (name, number) in wanted {
        assert_eq!(mark(name).map(|found| found.0), Some(number), "{name}");
    }
    let approximate: Vec<&str> = wanted.iter().map(|(name, _)| *name).filter(|name| mark(name).is_some_and(|found| !found.1)).collect();
    assert_eq!(approximate, ["diamond", "concave", "t_shape"]);
    assert_eq!(mark("nosuch"), None);
    assert_eq!(mark("Standard"), None, "the names are the schema's, in lower case");
}
