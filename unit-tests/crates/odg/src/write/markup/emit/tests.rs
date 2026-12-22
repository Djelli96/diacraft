use super::*;

/// A local name that is no NCName writes nothing, and one that comes from a file is refused in words with a value XML does not allow.
#[test]
fn a_local_name_that_is_no_name_is_never_written() {
    let mut work = WriteWork::default();
    let (mut scopes, scope) = Scopes::with_scope(&[], Some("draw"), None);
    let p = Pfx::of(&mut scopes, scope, &mut work);
    for bad in ["a=\"1\" b", "x>", "x y", "", "a:b", "1x", "x\"", "<x"] {
        assert_eq!(p.attr(Ns::Svg, bad, "v"), "", "{bad:?}");
        assert!(p.attr_checked(Ns::Svg, bad, "v").is_err(), "{bad:?}");
    }
    assert!(p.attr_checked(Ns::Svg, "x", "a\u{1}b").is_err(), "a value with a control character");
    assert_eq!(p.attr_checked(Ns::Svg, "x", "1cm").unwrap(), format!(" {}:x=\"1cm\"", p.svg));
}

#[test]
fn a_name_is_written_under_the_prefix_the_place_binds_to_odf_s_namespace_and_one_of_its_own_otherwise() {
    let mut work = WriteWork::default();
    // `svg` bound to the W3C's namespace is no prefix for ODF's: `svg1` is declared. The rest are as the place binds them.
    let (mut scopes, scope) = Scopes::with_scope(&[("svg", Ns::Svg)], Some("draw"), None);
    let p = Pfx::of(&mut scopes, scope, &mut work);
    assert_eq!((p.draw.as_str(), p.svg.as_str()), ("draw", "svg1"));
    assert_eq!((p.fo.as_str(), p.style.as_str(), p.text.as_str()), ("fo1", "style1", "text1"));
    assert!(p.declare.contains(&format!("xmlns:svg1=\"{SVG_URI}\"")) && !p.declare.contains("xmlns:draw"), "{}", p.declare);
    assert_eq!(p.attr(Ns::Svg, "x", "a\"b"), " svg1:x=\"a&quot;b\"");
    assert_eq!(p.without_declarations().declare, "");
    assert_eq!(p.of_ns(Ns::Draw), "draw");
    assert_eq!(p.of_ns(Ns::Fo), "fo1");
    assert_eq!(p.of_ns(Ns::Style), "style1");
    assert_eq!(p.of_ns(Ns::Text), "text1");
    assert_eq!(p.attr(Ns::Style, "name", "gr1"), " style1:name=\"gr1\"");
    assert_eq!(p.attr(Ns::Text, "style-name", "P1"), " text1:style-name=\"P1\"");
}
