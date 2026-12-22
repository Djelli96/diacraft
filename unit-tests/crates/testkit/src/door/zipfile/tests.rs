use super::*;

fn sample() -> Archive {
    Archive {
        entries: vec![
            Entry::new("mimetype", b"application/x-test".to_vec(), false),
            Entry::new("a/b.xml", b"<a>".repeat(200), true),
            Entry::new("empty", Vec::new(), true),
        ],
    }
}

#[test]
fn an_archive_is_taken_apart_and_written_again_with_the_same_entries() {
    let archive = sample();
    let bytes = archive.honest();
    assert_eq!(Archive::parse(&bytes), Some(archive.clone()));
    assert_eq!(Archive::parse(&bytes).map(|a| a.honest()), Some(bytes), "the same bytes on a second writing");
    assert_eq!(archive.find("a/b.xml"), Some(1));
    assert_eq!(archive.find("none"), None);
    assert!(archive.entries.get(1).is_some_and(Entry::is_xml) && !archive.entries.first().is_some_and(Entry::is_xml));
}

#[test]
fn what_this_writer_makes_is_read_by_the_projects_container_reader() {
    let limits = diacraft_container::Limits::default();
    let bytes = sample().honest();
    let read = diacraft_container::zip::Archive::read(&bytes, &limits).map(|a| a.entries().len());
    assert_eq!(read, Ok(3));
    // A lie the reader can see is refused in its words: a size, a checksum, a name that differs from the local header's.
    let archive = sample();
    let refused = |change: &dyn Fn(&mut Vec<Raw>)| {
        let mut raws = raws_of(&archive);
        change(&mut raws);
        let bytes = write_raw(&raws, &Tail::default());
        let mut zip = diacraft_container::zip::Archive::read(&bytes, &limits).ok()?;
        let mut work = diacraft_container::Work::default();
        (0..3).try_for_each(|i| zip.inflate(i, &mut work).map(drop)).err().map(|e| e.class())
    };
    assert_eq!(refused(&|_| {}), None);
    assert_eq!(refused(&|r| r[1].central_crc ^= 1), Some("zip_corrupt"));
    assert_eq!(refused(&|r| r[1].central_size += 1), Some("zip_corrupt"));
}

#[test]
fn a_lie_changes_the_field_and_leaves_the_rest() {
    let archive = sample();
    let honest = archive.honest();
    let mut raws = raws_of(&archive);
    raws[1].central_size = 7;
    raws[2].listed = false;
    let lying = write_raw(&raws, &Tail { count: Some(9), comment: b"hi".to_vec(), ..Tail::default() });
    assert_ne!(lying, honest);
    assert!(lying.ends_with(b"hi"));
    assert_eq!(u16_at(&lying, lying.len() - 2 - 22 + 10), Some(9), "the end record's count is the lie");
    assert_eq!(Archive::parse(&lying).map(|a| a.entries.len()), None, "nine records are claimed and two are there");
}
