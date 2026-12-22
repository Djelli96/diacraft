use super::*;

#[test]
fn each_browser_has_its_own_steps_and_a_window_of_its_own_needs_none() {
    assert_eq!(offer_for(Browser::Chromium, false, true), Offer::Prompt);
    assert_eq!(offer_for(Browser::Chromium, true, true), Offer::None);
    assert_eq!(offer_for(Browser::Safari, false, false), Offer::Steps(SAFARI_STEPS));
    assert_eq!(offer_for(Browser::Firefox, false, false), Offer::Steps(FIREFOX_STEPS));
    assert_eq!(offer_for(Browser::Chromium, false, false), Offer::Steps(CHROMIUM_STEPS));
    assert_eq!(offer_for(Browser::Other, false, false), Offer::Steps(OTHER_STEPS));
    for browser in [Browser::Chromium, Browser::Safari, Browser::Firefox, Browser::Other] {
        assert_eq!(offer_for(browser, true, false), Offer::None, "{browser:?}: in a window of its own there is nothing to offer");
    }
}

#[test]
fn the_words_name_what_they_are_about() {
    assert!(SAFARI_STEPS.contains("File") && SAFARI_STEPS.contains("Add to Dock"));
    assert!(FIREFOX_STEPS.contains("Linux") && FIREFOX_STEPS.contains("macOS"));
    assert!(LEAVE_WORDS.contains("Hold Esc"));
    assert!(UNLOCKED_WORDS.contains("Hold Esc"));
}
