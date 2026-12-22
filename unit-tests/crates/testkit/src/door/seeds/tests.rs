use super::*;

#[test]
fn the_seeds_of_each_format_are_built_in_code_and_are_what_they_say_they_are() {
    assert_eq!(vsdx().len(), 3);
    assert!(vsdx().iter().all(|s| s.archive.as_ref().is_some_and(|a| a.entries.len() > 4) && s.bytes.starts_with(b"PK")));
    assert_eq!(odg().len(), 3, "two by hand and one from the engine");
    assert!(odg().iter().all(|s| s.archive.is_some()));
    assert!(fodg().iter().all(|s| s.archive.is_none() && String::from_utf8_lossy(&s.bytes).contains("<office:document ")));
    assert_eq!(diacraft().len(), 4);
    assert!(diacraft().iter().all(|s| s.archive.is_some()));
    assert!(drawio().iter().all(|s| s.archive.is_none() && String::from_utf8_lossy(&s.bytes).contains("<mxfile")));
}

#[test]
fn seeds_are_the_same_bytes_on_every_build() {
    let names = |seeds: Vec<Seed>| seeds.into_iter().map(|s| (s.name, crc32fast::hash(&s.bytes))).collect::<Vec<_>>();
    assert_eq!(names(vsdx()), names(vsdx()));
    assert_eq!(names(drawio()), names(drawio()));
    // The seeds the engine writes too (a time that a save writes is pinned): a case is replayed from its number alone, in another run.
    assert_eq!(names(odg()), names(odg()));
    assert_eq!(names(diacraft()), names(diacraft()));
}
