use super::*;

#[test]
fn every_family_draws_each_position_with_a_frame_and_steps_its_ink_by_rank() {
    for look in Look::ALL {
        let inks: Vec<Rgb> = Kind::POSITIONS.iter().map(|k| rank_ink(look, *k)).collect();
        assert_ne!(inks.first(), inks.get(1), "{look:?}: the manager is lighter than the executive");
        for kind in Kind::POSITIONS {
            let design = position(look, kind, (1.6, 0.9));
            let frames = design.members.iter().filter(|m| m.part == "frame").count();
            assert_eq!(frames, usize::from(look != Look::Compact), "{look:?} {kind:?}: one frame, none on a Compact card");
            let count = design.members.len();
            let want = match look {
                Look::Stack | Look::Tab => 3,
                Look::Compact => 4,
                _ => 2,
            };
            assert_eq!(count, want, "{look:?} {kind:?}: M4's members");
            assert!(!design.card.paths.is_empty(), "{look:?} {kind:?}");
            if let Some(at) = band(look, kind) {
                assert_eq!(design.members[at].part, "look", "{look:?} {kind:?}: the band is a look");
            }
        }
    }
}
