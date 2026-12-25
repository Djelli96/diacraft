use super::*;

fn href(page: u32, shape: u32, holder: Holder, text: &str) -> HrefAt {
    HrefAt { page: Some(page), shape, holder, href: text.to_owned() }
}

fn gone(shapes: &[u32]) -> HashMap<u32, Vec<bool>> {
    let mut flags = vec![false; 8];
    for s in shapes {
        flags[*s as usize] = true;
    }
    HashMap::from([(0, flags)])
}

#[test]
fn a_deleted_frames_object_folder_file_and_replacement_go_and_a_shared_one_stays() {
    let names = [
        "Object 1/content.xml",
        "Object 1/styles.xml",
        "Object 2",
        "ObjectReplacements/Object 1",
        "ObjectReplacements/Object 2",
        "Pictures/a.png",
        "Pictures/b.png",
        "content.xml",
    ];
    let hrefs = vec![
        href(0, 1, Holder::Object, "./Object 1"),
        href(0, 1, Holder::Image, "./ObjectReplacements/Object 1"),
        href(0, 2, Holder::Ole, "./Object%202"),
        href(0, 2, Holder::Image, "ObjectReplacements/Object 2"),
        href(0, 3, Holder::Image, "Pictures/a.png"),
        href(0, 3, Holder::Image, "Pictures/b.png"),
        href(0, 4, Holder::Image, "Pictures/a.png"),
        href(0, 5, Holder::Image, "ObjectReplacements/Object 2"),
    ];
    let flags = gone(&[1, 2, 3]);
    let found = doomed(&[PartRefs { hrefs: &hrefs, gone: &flags }], &names, &HashSet::new());
    let mut entries: Vec<&str> = found.entries.iter().map(String::as_str).collect();
    entries.sort_unstable();
    // Shape 5 still shows Object 2's replacement, so it stays; Object 2 itself goes with shape 2. Shape 4 still shows a picture of the plain frame 3.
    assert_eq!(entries, ["Object 1/content.xml", "Object 1/styles.xml", "Object 2", "ObjectReplacements/Object 1", "Pictures/b.png"]);
    assert!(found.rows.contains("Object 1/") && found.rows.contains("Object 1") && found.rows.contains("Object 2"));
    assert!(!found.rows.contains("ObjectReplacements/Object 2") && !found.rows.contains("Pictures/a.png"));
    // A picture only a deleted plain frame named goes with its row.
    assert!(found.rows.contains("Pictures/b.png"), "{found:?}");
}

#[test]
fn a_deleted_picture_frame_takes_no_folder_and_no_entry_that_the_drawing_holds_or_another_element_names_as_written() {
    let names = ["Pictures/a.png", "Pictures/c%20d.png", "Pictures/plan.pdf"];
    let hrefs = vec![
        href(0, 1, Holder::Image, "Pictures"),
        href(0, 1, Holder::Image, "./Pictures/plan.pdf"),
        href(0, 1, Holder::Image, "Pictures/c%2520d.png"),
        href(0, 2, Holder::Image, "./Pictures/c%20d.png"),
    ];
    let flags = gone(&[1]);
    let of = |held: &[&str]| {
        let found = doomed(&[PartRefs { hrefs: &hrefs, gone: &flags }], &names, &held.iter().copied().collect());
        let mut entries: Vec<String> = found.entries.into_iter().collect();
        entries.sort_unstable();
        entries
    };
    assert_eq!(of(&["Pictures/plan.pdf"]), Vec::<String>::new());
    assert_eq!(of(&[]), ["Pictures/plan.pdf"]);
}

#[test]
fn nothing_structural_is_ever_doomed() {
    let names = ["META-INF/manifest.xml", "Thumbnails/thumbnail.png", "content.xml", "mimetype", "styles.xml"];
    let hrefs = vec![
        href(0, 1, Holder::Object, "content.xml"),
        href(0, 1, Holder::Ole, "./META-INF/manifest.xml"),
        href(0, 1, Holder::Object, "Thumbnails"),
        href(0, 1, Holder::Object, "/"),
        href(0, 1, Holder::Object, ""),
        href(0, 1, Holder::Ole, "mimetype"),
        href(0, 1, Holder::Object, "../styles.xml"),
    ];
    let flags = gone(&[1]);
    let found = doomed(&[PartRefs { hrefs: &hrefs, gone: &flags }], &names, &HashSet::new());
    assert!(found.entries.is_empty() && found.rows.is_empty(), "{found:?}");
}
