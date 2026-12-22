use super::*;

#[test]
fn a_content_refusal_in_either_form_fails_the_comparison() {
    let limits = Limits::default();
    let (plain, packed) = recipe_forms(&[], 0);
    assert_eq!(same_page(plain.as_bytes(), packed.as_bytes(), &limits), Ok(()));
    // Stand in for a semantic refusal from either read, with a tiny malformed envelope.
    let malformed = b"<mxfile><diagram></mxfile>";
    assert_eq!(diacraft_mxfile::read(malformed, &limits).unwrap_err().class, "xml_malformed");
    for (a, b) in [(plain.as_bytes(), malformed.as_slice()), (malformed.as_slice(), packed.as_bytes())] {
        assert!(same_page(a, b, &limits).unwrap_err().contains("xml_malformed"));
    }
}

#[test]
fn one_encoding_can_reach_its_own_resource_limit() {
    let (plain, packed) = recipe_forms(&[], 0);
    let plain_work = diacraft_mxfile::read(plain.as_bytes(), &Limits::default()).unwrap().report.work.total();
    for (limits, class) in [
        (Limits { max_page_text: plain.len() as u64, ..Limits::default() }, "drawio_too_large"),
        (Limits { max_read_work: plain_work, ..Limits::default() }, "drawio_too_complex"),
    ] {
        let (mut pw, mut cw) = (ReadWork::default(), ReadWork::default());
        assert!(read_counted(plain.as_bytes(), &limits, &mut pw).is_ok());
        assert_eq!(read_counted(packed.as_bytes(), &limits, &mut cw).unwrap_err().class, class);
        assert!(pw.total() <= limits.max_read_work && cw.total() <= limits.max_read_work);
        assert_eq!(same_page(plain.as_bytes(), packed.as_bytes(), &limits), Ok(()));
    }
}
