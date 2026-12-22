//! The pure parts of the Spelling window: the line round a word, the walk's end after a change, the side the card takes and what each button needs.

use diacraft_engine::Session;
use egui::{Rect, pos2, vec2};
use egui_kittest::Harness;
use serde_json::json;

use super::answer::{Stop, line_around, move_end, stop_of, unchecked_of};
use super::place::{Side, side_for};
use super::{Act, SpellingDialog, Stage};
use crate::app::DiacraftApp;

#[test]
fn the_line_round_a_word_is_cut_at_its_line_and_at_thirty_characters() {
    assert_eq!(line_around("teh cat", 0, 3), (String::new(), " cat".to_owned()));
    assert_eq!(line_around("one\ntwo teh six\nfour", 8, 11), ("two ".to_owned(), " six".to_owned()));
    let long = format!("{}teh{}", "a".repeat(40), "b".repeat(40));
    let (before, after) = line_around(&long, 40, 43);
    assert_eq!(before, format!("\u{2026}{}", "a".repeat(30)));
    assert_eq!(after, format!("{}\u{2026}", "b".repeat(30)));
    assert_eq!(line_around("ab", 5, 9), ("ab".to_owned(), String::new()), "past the end is the end");
}

#[test]
fn the_walk_end_moves_with_a_change_before_it_in_its_own_shape() {
    let resume = json!({"page": 1, "id": 2, "nth": 0, "at": 4});
    let mut until = json!({"page": 1, "id": 2, "nth": 0, "at": 10});
    move_end(&mut until, &resume, 7, 9);
    assert_eq!(until["at"], 12, "a longer word before the end moves it on");
    let mut until = json!({"page": 1, "id": 2, "nth": 0, "at": 10});
    move_end(&mut until, &resume, 7, 3);
    assert_eq!(until["at"], 6, "a deletion before the end moves it back");
    let mut until = json!({"page": 1, "id": 2, "nth": 0, "at": 0});
    move_end(&mut until, &resume, 7, 9);
    assert_eq!(until["at"], 0, "an end before the change stands");
    let mut until = json!({"page": 1, "id": 3, "nth": 0, "at": 10});
    move_end(&mut until, &resume, 7, 9);
    assert_eq!(until["at"], 10, "another shape's end stands");
}

#[test]
fn a_finding_and_the_languages_not_checked_are_read_from_the_answer() {
    let found = json!({"page": 1, "id": 2, "start": 3, "end": 6, "word": "teh", "kind": "spelling", "locked": true, "suggestions": ["the", "tea"]});
    let stop = stop_of(&found).unwrap();
    assert_eq!((stop.page, stop.id, stop.start, stop.end, stop.word.as_str()), (1, 2, 3, 6, "teh"));
    assert_eq!((stop.repeated, stop.locked, stop.suggestions.len()), (false, true, 2));
    assert_eq!(stop_of(&json!({"page": 1})), None);
    let answer = json!({"unchecked": [{"language": "de-DE", "name": "German (Germany)", "why": "no dictionary (look for de_DE)"}]});
    assert_eq!(unchecked_of(&answer), [("German (Germany)".to_owned(), "no dictionary (look for de_DE)".to_owned())]);
}

#[test]
fn the_card_stands_away_from_the_word() {
    let wide = Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 800.0));
    let card = vec2(440.0, 340.0);
    assert_eq!(side_for(wide, card, pos2(900.0, 400.0)), Side::Left);
    assert_eq!(side_for(wide, card, pos2(300.0, 400.0)), Side::Right);
    let narrow = Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, 800.0));
    assert_eq!(side_for(narrow, card, pos2(300.0, 600.0)), Side::Top);
    assert_eq!(side_for(narrow, card, pos2(300.0, 100.0)), Side::Bottom);
    let at = Side::Right.rect(wide, card);
    assert_eq!((at.right(), at.center().y), (1188.0, 400.0));
}

fn at(stop: Stop) -> SpellingDialog {
    let mut dialog = SpellingDialog::new(json!({}));
    dialog.change_to = "the".to_owned();
    dialog.stage = Stage::Found(Box::new(stop));
    dialog
}

fn enabled(dialog: &SpellingDialog) -> Vec<&'static str> {
    Act::NAMES.iter().filter(|(_, act)| dialog.allows(*act).is_ok()).map(|(name, _)| *name).collect()
}

#[test]
fn the_buttons_follow_the_word() {
    let word = Stop { word: "teh".to_owned(), ..Stop::default() };
    assert_eq!(enabled(&at(word.clone())), ["ignore", "ignore_all", "add", "change", "change_all", "cancel"], "LANG-DIALOG");
    let repeated = Stop { repeated: true, ..word.clone() };
    assert_eq!(enabled(&at(repeated)), ["ignore", "ignore_all", "add", "delete", "delete_all", "cancel"]);
    let locked = Stop { locked: true, ..word.clone() };
    assert_eq!(enabled(&at(locked)), ["ignore", "ignore_all", "add", "cancel"], "V6");
    let mut empty = at(word);
    empty.change_to.clear();
    assert!(empty.allows(Act::Change).is_err() && empty.allows(Act::ChangeAll).is_err());
    assert_eq!(enabled(&SpellingDialog::new(json!({}))), ["cancel"], "while it searches");
}

#[test]
fn a_failed_search_shows_the_error_and_not_the_complete_message() {
    let mut session = Session::isolated();
    session.execute("file.new", &json!({})).unwrap();
    let mut window = Harness::builder().with_size([1280.0, 800.0]).with_step_dt(1.0 / 60.0).build_eframe(|_| {
        DiacraftApp::new(session, None)
            .with_inline_dictionaries()
            .with_inline_pictures(crate::render_worker::bundled_drawer())
            .with_clock(crate::clock::Clock::manual())
    });
    window.run();
    window.state_mut().open_spelling(Some(json!({"page": 1}))).unwrap();
    window.step();
    assert!(window.state().element("spelling.error").is_some(), "the card says why the search stopped");
    assert!(window.state().element("spelling.complete").is_none(), "and does not say the check is complete");
}
