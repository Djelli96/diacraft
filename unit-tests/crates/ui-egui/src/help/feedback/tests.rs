use super::*;

#[test]
fn the_body_names_the_program_and_gives_the_person_a_heading() {
    let text = body("1.2.3", "v1.2.3-4-gabc", "Linux", "English");
    assert_eq!(text, "DiaCraft 1.2.3 (v1.2.3-4-gabc), Linux, English\n\n### What happened, or what you would like\n\n");
}

#[test]
fn the_system_is_said_as_a_person_says_it() {
    assert_eq!(system(OperatingSystem::Mac, false), "macOS");
    assert_eq!(system(OperatingSystem::Windows, false), "Windows");
    assert_eq!(system(OperatingSystem::Nix, false), "Linux");
    assert_eq!(system(OperatingSystem::Android, false), "another system");
    assert_eq!(system(OperatingSystem::Nix, true), "web browser on Linux");
}

/// The address is at most 1,500 bytes of body, cut where no character and no escape is split, however long the language's name is.
#[test]
fn a_long_language_name_is_cut_between_characters() {
    for name in ["é".repeat(3_000), "€".repeat(3_000), format!("{}é€", "a".repeat(3_000))] {
        let url = diacraft_help::url::feedback_url(&body("0.2.3", "abc", "Linux", &name));
        let encoded = url.split_once("?body=").unwrap().1;
        assert!(encoded.len() <= 1_500, "{} bytes", encoded.len());
        let read = diacraft_help::url::feedback_body_of(&url).expect("no escape and no character is split");
        assert!(read.starts_with("DiaCraft 0.2.3 (abc), Linux, "), "{read}");
    }
}
