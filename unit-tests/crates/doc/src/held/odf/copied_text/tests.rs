use super::*;
use crate::held::stamp::Stamp;
use crate::sheet::raw::RawNode;

fn element(name: &str, attrs: &[(&str, &str)]) -> Arc<RawElement> {
    Arc::new(RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: Vec::<RawNode>::new() })
}

/// A paragraph with a style, a span that has an element of its own, and a link.
fn held() -> OdfText {
    let styled = OdfTextStyle { name: Some(Arc::from("P1")), stamp: Some(Stamp(7)), held: Vec::new() };
    let span = OdfRun { from: 0, to: 4, style: styled.clone(), element: Some(element("text:span", &[("text:class-names", "a")])) };
    let link = OdfRun { from: 4, to: 9, style: OdfTextStyle::default(), element: Some(element("text:a", &[("xml:id", "x"), ("xlink:href", "u")])) };
    let paragraph = OdfParagraph { style: styled, characters: Some(Stamp(9)), runs: vec![span, link], ..OdfParagraph::default() };
    OdfText { paragraphs: vec![paragraph], ..OdfText::default() }
}

#[test]
fn a_copy_keeps_the_links_at_their_places_and_no_style() {
    let copy = copied_text(&held(), |el| Some(RawElement { attrs: without_names(&el.attrs, |_| false), ..el.clone() }));
    let paragraph = &copy.paragraphs[0];
    assert_eq!((paragraph.characters, &paragraph.style), (Some(Stamp(9)), &OdfTextStyle::default()));
    let runs: Vec<_> =
        paragraph.runs.iter().map(|run| (run.from, run.to, run.element.as_ref().map(|el| (&*el.name, el.attrs.iter().count())))).collect();
    assert_eq!(runs, [(0, 4, None), (4, 9, Some(("text:a", 1)))], "each run stands where it did, and the span is none");
    assert!(held().is_of_a_file() && !copy.is_of_a_file());
}

#[test]
fn a_link_that_the_caller_does_not_keep_goes() {
    assert!(copied_text(&held(), |_| None).paragraphs[0].runs.iter().all(|run| run.element.is_none()));
}

#[test]
fn an_element_loses_its_own_name_and_the_names_of_styles_that_are_not_held() {
    let attrs =
        [("text:style-name", "Link"), ("text:visited-style-name", "T3"), ("text:class-names", "Link T3"), ("xml:id", "x"), ("office:name", "n")];
    let left = without_names(&RawAttrs::from_pairs(attrs), |style| style == "Link");
    assert_eq!(left.iter().collect::<Vec<_>>(), [("text:style-name", "Link"), ("office:name", "n")]);
}
