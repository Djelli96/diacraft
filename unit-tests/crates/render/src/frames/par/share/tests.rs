use super::*;

#[test]
fn the_evaluators_steps_are_cut_into_parts_that_do_not_add_up_to_more_than_a_part_over_the_frames() {
    for shares in [1usize, 2, 7, 62, 64, 1000] {
        let each = steps_for_each(shares);
        let all = each * shares as u64;
        assert!(all >= THEME_STEPS && all < THEME_STEPS + shares as u64, "{shares} shares: {all} steps in all");
    }
    assert_eq!(steps_for_each(0), THEME_STEPS, "no shares is one");
    assert!(steps_for_each(62) < THEME_STEPS / 60, "a share of 62 does not have the frame's steps");
}

fn spent(drawn: usize, pushed: usize, blurs: usize) -> Counts {
    Counts { drawn, pushed, blurs, ..Counts::default() }
}

#[test]
fn the_tally_stops_every_share_when_their_sum_passes_a_budget_and_not_before() {
    let limits = Limits { max_shapes: 100, max_rows: 1000, max_text_chars: 50, max_label_chars: 50, ..Limits::default() };
    let tally = Tally::new(limits, 1000);
    // Ten shares of 3 shapes and 4 steps each: 30 drawn and 40 steps, and `drawn + 2 * steps` is 110 at the last, past 100.
    for share in 0..10 {
        assert!(!tally.aborted(), "share {share}: not yet");
        tally.add(&spent(3, 4, 0));
    }
    assert!(tally.aborted(), "the shares together passed the count of shapes");
    // Blurs: 400 are allowed, the 401st is not.
    let tally = Tally::new(Limits::default(), usize::MAX);
    tally.add(&spent(0, 0, MAX_BLURS_PER_FRAME));
    assert!(!tally.aborted(), "400 blurs are the cap");
    tally.add(&spent(0, 0, 1));
    assert!(tally.aborted());
    // Characters of text, rows, recorded steps.
    let tally = Tally::new(limits, 1000);
    tally.add(&Counts { text_chars: 50, ..Counts::default() });
    assert!(!tally.aborted());
    tally.add(&Counts { text_chars: 1, ..Counts::default() });
    assert!(tally.aborted());
    let tally = Tally::new(limits, 10);
    tally.add(&Counts { nodes: 10, ..Counts::default() });
    assert!(!tally.aborted());
    tally.add(&Counts { nodes: 1, ..Counts::default() });
    assert!(tally.aborted());
    let tally = Tally::new(limits, 1000);
    tally.add(&Counts { rows: 1000, ..Counts::default() });
    assert!(tally.aborted(), "the rows stop the frame at the cap, as the walk's own count does");
}

#[test]
fn a_share_that_cannot_be_walked_here_stops_the_others() {
    let tally = Tally::new(Limits::default(), usize::MAX);
    assert!(!tally.aborted());
    tally.abort();
    assert!(tally.aborted());
}
