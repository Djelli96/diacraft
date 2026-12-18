use diacraft_doc::lang;

use super::English;
use crate::sources::{Load, Source, Sources, State};

fn tag(text: &str) -> diacraft_doc::lang::Tag {
    lang::parse(text).unwrap()
}

#[test]
fn a_tag_reads_one_english_and_another_language_reads_none() {
    for (text, english) in [
        ("en", English::UnitedStates),
        ("en-US", English::UnitedStates),
        ("en-ZW", English::UnitedStates),
        ("en-NZ", English::Britain),
        ("en-IN", English::Britain),
        ("en-GB", English::Britain),
        ("en-CA", English::Canada),
        ("en-AU", English::Australia),
    ] {
        assert_eq!(English::of(&tag(text)), Some(english), "{text}");
    }
    for text in ["de-DE", "fr", "x-none", "ja-JP"] {
        assert_eq!(English::of(&tag(text)), None, "{text}");
    }
}

/// An English the host gives is on its way until its pair is here, whatever the program carries.
#[test]
fn an_english_the_host_gives_loads_until_it_is_registered() {
    let sources = Sources::new(Load::Now);
    sources.offer(&[English::UnitedStates]);
    assert_eq!(sources.load_now(&tag("en-US")), State::Loading);
    assert!(sources.available().iter().any(|(language, source)| language == "en-US" && *source == Source::Registered));
    sources.register(&tag("en-US"), b"SET UTF-8\n", b"1\nhello\n").unwrap();
    assert!(English::UnitedStates.is_registered());
    assert_eq!(sources.load_now(&tag("en-US")), State::Ready(Source::Registered));
}

#[test]
fn an_english_that_is_withdrawn_is_read_as_the_program_has_it() {
    let sources = Sources::new(Load::Now);
    sources.offer(&[English::Britain]);
    assert_eq!(sources.load_now(&tag("en-GB")), State::Loading);
    sources.withdraw(English::Britain);
    assert_ne!(sources.load_now(&tag("en-GB")), State::Loading);
}
