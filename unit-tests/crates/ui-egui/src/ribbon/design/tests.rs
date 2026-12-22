use super::*;

#[test]
fn a_set_of_the_drawing_is_drawn_by_a_cut_and_escaped_name_and_commanded_by_its_own() {
    // A drawing from elsewhere may hold a name of any length with any characters.
    let name = format!("Harbour\n{}", "q".repeat(100_000));
    let set = json!({"name": name, "colours": {"accents": ["#111111", "#222222", "#333333", "#444444", "#555555", "#666666"], "dark": "#000000", "light": "#ffffff", "background": "#f0f0f0"}});
    let tile = parse_custom(&set).unwrap();
    assert_eq!(tile.name, name, "commands take the name as it is");
    assert!(tile.label.chars().count() <= diacraft_engine::theme::MAX_SET_NAME_CHARS + 1, "{}", tile.label.chars().count());
    assert!(!tile.label.contains('\n') && tile.label.starts_with("Harbour"), "{:?}", tile.label);
    // A set with a colour missing is no row.
    let broken = json!({"name": "Quay", "colours": {"accents": ["#111111"], "dark": "#000000", "light": "#ffffff", "background": "#f0f0f0"}});
    assert!(parse_custom(&broken).is_none());
}
