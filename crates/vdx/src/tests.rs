use super::*;

fn utf16(text: &str, little: bool, mark: bool) -> Vec<u8> {
    let units = text.encode_utf16().flat_map(|unit| if little { unit.to_le_bytes() } else { unit.to_be_bytes() });
    let mark: &[u8] = match (mark, little) {
        (false, _) => &[],
        (true, true) => &[0xFF, 0xFE],
        (true, false) => &[0xFE, 0xFF],
    };
    mark.iter().copied().chain(units).collect()
}

#[test]
fn a_document_is_told_by_its_root_whatever_comes_before_it() {
    let root = format!("<{0} xmlns='http://schemas.microsoft.com/visio/2003/core'/>", ns::ROOT); // brand-ok: a namespace the format defines
    for xml in [
        root.clone(),
        format!("<?xml version='1.0' encoding='utf-8' ?>\n<!-- c -->\n<?integrity key='x'?>\n{root}"),
        format!("<{0}><Pages/></{0}>", ns::ROOT),
        format!("\u{feff}{root}"),
        format!("{}{}", root.replace("/>", ">"), "\u{e9}".repeat(SNIFFED_BYTES)),
    ] {
        assert!(sniff(xml.as_bytes()), "{}", &xml[..60.min(xml.len())]);
    }
    for (little, mark) in [(true, true), (false, true), (true, false), (false, false)] {
        assert!(sniff(&utf16(&root, little, mark)), "UTF-16, little {little}, mark {mark}");
    }
    for other in ["", "<", "<svg/>", "PK\u{3}\u{4}", "<a:b xmlns:a='urn:x'/>"] {
        assert!(!sniff(other.as_bytes()), "{other:?}");
    }
    assert!(!sniff(format!("<{} xmlns='urn:example:other'/>", ns::ROOT).as_bytes()));
}

#[test]
fn a_head_of_a_long_document_with_no_mark_stops_at_the_sniffed_bytes() {
    let long = utf16(&format!("<{}>{}</{}>", ns::ROOT, "a".repeat(SNIFFED_BYTES), ns::ROOT), true, false);
    assert_eq!(&long[..2], &[b'<', 0]);
    let head = head(&long);
    assert!(head.len() <= SNIFFED_BYTES + 2, "the head holds {} bytes", head.len());
    assert!(sniff(&long));
}

#[test]
fn a_head_that_ends_inside_a_character_is_still_told() {
    for before in 0..4 {
        let xml = format!("<{0}>{1}{2}</{0}>", ns::ROOT, "a".repeat(before), "\u{1F600}".repeat(SNIFFED_BYTES));
        assert!(sniff(xml.as_bytes()) && sniff(&utf16(&xml, true, true)) && sniff(&utf16(&xml, false, true)), "{before}");
    }
    let mut cut = format!("<{}/>", ns::ROOT).into_bytes();
    cut.push(0xF0);
    assert!(!sniff(&cut), "a whole file that is not text is none");
}

#[test]
fn a_utf_16_document_with_no_mark_gets_one_and_any_other_is_left_as_it_is() {
    assert_eq!(&marked(&utf16("<a/>", true, false))[..2], &[0xFF, 0xFE]);
    assert_eq!(&marked(&utf16("<a/>", false, false))[..2], &[0xFE, 0xFF]);
    for whole in [utf16("<?xml version='1.0'?><a/>", true, false), utf16("<a/>", true, true), b"<a/>".to_vec(), b"<".to_vec(), Vec::new()] {
        assert!(matches!(marked(&whole), Cow::Borrowed(_)));
    }
}
