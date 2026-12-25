use diacraft_container::Work;
use diacraft_container::xml::scan::{ScanError, TagKind, scan_tags};

use super::*;

/// The names of the attributes of each start tag of `part`, `None` for a tag that is not well formed, or the refusal.
fn names(part: &str, limits: &XmlLimits) -> Result<Vec<Option<Vec<String>>>, XmlError> {
    let (mut attrs, mut all) = (Attributes::new(limits), Vec::new());
    let scanned = scan_tags(part.as_bytes(), &XmlLimits::default(), &mut Work::default(), |tag| {
        if tag.kind != TagKind::Close {
            let read = attrs.enter(part.as_bytes(), tag)?;
            all.push(read.then(|| attrs.of_tag.iter().map(|attr| part[attr.name.0..attr.name.1].to_owned()).collect()));
        }
        Ok(())
    });
    match scanned {
        Ok(()) => Ok(all),
        Err(ScanError::Visit(error)) => Err(error),
        Err(ScanError::Xml(error)) => panic!("{error}"),
    }
}

#[test]
fn the_attributes_are_those_of_one_tag() {
    let read = names(r#"<a x="1" y='=='><b/><c z=""/></a>"#, &XmlLimits::default()).unwrap();
    assert_eq!(read, [Some(vec!["x".to_owned(), "y".to_owned()]), Some(Vec::new()), Some(vec!["z".to_owned()])]);
}

#[test]
fn a_part_of_more_attributes_than_a_read_takes_is_refused() {
    let limits = XmlLimits { max_nodes: 4, ..XmlLimits::default() };
    assert!(names(r#"<a x="1" y="2"><b x="3" y="4"/></a>"#, &limits).is_ok());
    for part in [r#"<a x="1" y="2"><b x="3" y="4"/><c x="5"/></a>"#, r#"<a b="" c="" d="" e="" f=""/>"#] {
        assert_eq!(names(part, &limits), Err(XmlError::TooManyNodes { limit: 4 }), "{part}");
    }
}

#[test]
fn an_attribute_longer_than_a_read_takes_is_refused() {
    let limits = XmlLimits { max_attr_bytes: 3, ..XmlLimits::default() };
    assert!(names(r#"<a xyz="123"/>"#, &limits).is_ok());
    for part in [r#"<a x="1234"/>"#, r#"<a wxyz="1"/>"#] {
        assert_eq!(names(part, &limits), Err(XmlError::AttributeTooLarge { limit: 3 }), "{part}");
    }
}
