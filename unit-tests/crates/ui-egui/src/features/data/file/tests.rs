#[test]
fn the_files_used_before_are_newest_first_without_repeats_and_capped() {
    let mut recent = Recent::default();
    for n in 0..(MOST_RECENT + 3) {
        recent.remember(&format!("{n}.csv"));
    }
    recent.remember("5.csv");
    let offered = recent.offered(Wanted::Any);
    assert_eq!(offered.len(), MOST_RECENT);
    assert_eq!(offered[0], "5.csv");
    assert_eq!(offered.iter().filter(|p| *p == "5.csv").count(), 1);
    assert!(recent.offered(Wanted::Workbook).is_empty(), "a text file is no workbook");
}
