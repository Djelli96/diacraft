use super::*;

#[test]
fn the_words_of_the_caps_are_the_spec_s() {
    assert_eq!(Refusal::Bytes(500).words(), "the EMF picture would pass 500 bytes");
    assert_eq!(Refusal::Records.words(), "the EMF picture would hold more than 1,000,000 records");
    assert_eq!(Refusal::Points.words(), "the EMF picture would hold more than 4,000,000 points");
    assert_eq!(Refusal::Saves.words(), "the EMF picture would nest more than 64 clips");
    assert_eq!(Refusal::Clips.words(), "the EMF picture would hold more than 100,000 clips");
    assert_eq!(Refusal::ClipPoints.words(), "a clip of the EMF picture would hold more than 250,000 points");
    assert_eq!(Refusal::DualSaves.words(), "the EMF picture would nest more than 31 clips");
    assert_eq!(Refusal::DualClipPoints.words(), "a clip of the EMF picture would hold more than 125,000 points");
    assert_eq!(Refusal::Reader.words(), "the EMF picture would take a reader more than 8,000,000 points or 40,000,000 units of work");
    assert_eq!(Refusal::Area(201.0, 1.0).words(), "201 by 1 inches are past the 200 of an EMF picture");
    assert_eq!(Refusal::Area(200.5, 0.25).words(), "200.5 by 0.25 inches are past the 200 of an EMF picture");
}
