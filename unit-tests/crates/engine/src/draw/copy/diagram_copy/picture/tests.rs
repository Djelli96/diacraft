use super::*;

fn media(content_type: &str, bytes: &[u8]) -> Media {
    Media { part: Arc::from("p"), content_type: Arc::from(content_type), bytes: Arc::from(bytes) }
}

#[test]
fn pictures_of_the_kinds_a_diagram_shows_have_an_address_and_others_none() {
    assert_eq!(address("image/png", b"\x89PNG").as_deref(), Some("data:image/png,iVBORw=="));
    assert_eq!(address("image/x-ms-bmp", b"BM").as_deref(), Some("data:image/bmp,Qk0="));
    assert_eq!(address("image/webp", b"RIFF").as_deref(), Some("data:image/webp,UklGRg=="));
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>"#;
    assert_eq!(
        address("image/svg+xml", svg).as_deref(),
        Some("data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20width%3D%221%22%20height%3D%221%22%2F%3E")
    );
    assert_eq!(address("image/svg+xml", b"\xff\xfe"), None);
    for other in ["image/x-emf", "image/x-wmf", "image/tiff", "application/octet-stream"] {
        assert_eq!(address(other, b"x"), None, "{other}");
    }
}

#[test]
fn each_picture_is_encoded_once_and_all_are_held_to_the_budget() {
    let one = media("image/png", b"\x89PNG");
    let two = media("image/png", b"\x89PNG");
    let each = address("image/png", b"\x89PNG").map(|a| a.len()).unwrap_or(0);
    let mut pictures = Pictures::new(each * 2);
    let first = pictures.address(&one).unwrap();
    let again = pictures.address(&two).unwrap();
    assert!(Arc::ptr_eq(&first, &again), "one picture, one encoding");
    assert_eq!(pictures.address(&one), None, "a third use passes the budget");
}
