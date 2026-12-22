use super::*;

#[test]
fn an_attribute_value_resolves_the_five_entities_and_numeric_references() {
    assert_eq!(unescape(b"a&amp;b"), "a&b");
    assert_eq!(unescape(b"a&lt;b"), "a<b");
    assert_eq!(unescape(b"a&gt;b"), "a>b");
    assert_eq!(unescape(b"a&quot;b"), "a\"b");
    assert_eq!(unescape(b"a&apos;b"), "a'b");
    assert_eq!(unescape(b"&#65;&#x42;&#x63;"), "ABc");
    assert_eq!(unescape(b"Pictures/a&amp;b&#46;png"), "Pictures/a&b.png");
    assert_eq!(unescape(b"no references"), "no references");
}

#[test]
fn what_is_no_reference_is_kept_as_written() {
    // An unknown name, no semicolon, a body past the longest reference, a lone `&`, a bad number, a number that is no character.
    for text in ["a&nbsp;b", "a&b", "a&amp", "a&abcdefghijklm;b", "a&", "&;", "&#xZZ;", "&#;", "&#xD800;", "&#1114112;"] {
        assert_eq!(unescape(text.as_bytes()), text, "{text}");
    }
    // The kept `&` does not hide a reference after it.
    assert_eq!(unescape(b"&&amp;"), "&&");
    // What is no number: a sign, a capital X, a digit past the radix, a reference with no end.
    for text in ["&#+65;", "&#X41;", "&#x4G;", "&#4A;", "&#65", "&#x41"] {
        assert_eq!(unescape(text.as_bytes()), text, "{text}");
    }
}

/// A numeric reference of any length is read as the XML parser reads it, so the manifest's root row `&#0000000047;` is `/`.
#[test]
fn a_numeric_reference_has_no_length_cap() {
    assert_eq!(unescape(b"&#0000000047;"), "/");
    assert_eq!(unescape(b"&#x000000000002F;"), "/");
    assert_eq!(unescape(format!("a&#{}47;b", "0".repeat(100_000)).as_bytes()), "a/b");
    assert_eq!(unescape(format!("&#x{}41;", "0".repeat(100_000)).as_bytes()), "A");
    // A value past the characters is no character, however it is written, and the digits after it do not wrap round to one.
    assert_eq!(unescape(b"&#99999999999999999999;"), "&#99999999999999999999;");
    let wraps = format!("&#{}0000000000;", "9".repeat(50));
    assert_eq!(unescape(wraps.as_bytes()), wraps);
    // Each reference of a value of many is read where it is.
    assert_eq!(unescape(b"&#0000000065;&#x0000000042;&amp;&#67;"), "AB&C");
}

/// The work is the value's length: counted in the bytes looked at after each `&`, for the shapes that cost the most: a value of nothing but `&`,
/// of `&#` over and over, of references that are never ended, and one reference of very many digits (a quadratic scan for the `;` of each `&` took
/// the square of the length).
#[test]
fn the_work_of_unescaping_is_the_length_of_the_value() {
    let big = 200_000usize;
    let shapes: Vec<(&str, String)> = vec![
        ("only ampersands", "&".repeat(big)),
        ("hash after hash", "&#".repeat(big / 2)),
        ("hex digits never ended", "&#x1".repeat(big / 4)),
        ("digits then another reference", "&#1".repeat(big / 3)),
        ("references ended", "&#65;".repeat(big / 5)),
        ("names", "&amp;&lt;&gt;&quot;&apos;".repeat(big / 25)),
        ("one long reference", format!("&#{};", "0".repeat(big))),
        ("a long number and no end", format!("&#{}", "7".repeat(big))),
    ];
    for (what, value) in shapes {
        let mut steps = 0u64;
        let out = unescape_counted(value.as_bytes(), &mut steps);
        // Every byte of the value costs a step or two (the five names are each compared); never the square of the value.
        assert!(steps <= 7 * value.len() as u64, "{what}: {steps} steps for {} bytes", value.len());
        assert!(!out.is_empty(), "{what}");
    }
    // A value of 4,000 bytes of `&` and one of 8,000 differ by the factor of their lengths: 6 steps a byte at most, and the same at both.
    let steps = |n: usize| {
        let mut steps = 0;
        unescape_counted("&".repeat(n).as_bytes(), &mut steps);
        steps
    };
    assert_eq!(steps(8_000), 2 * steps(4_000));
    // The unit is exact: one step for each name compared (the five are tried in order), and the digits of a number and one more for the byte that
    // ended it, whatever the radix.
    let steps_of = |text: &str| {
        let mut steps = 0;
        unescape_counted(text.as_bytes(), &mut steps);
        steps
    };
    for (text, steps) in [
        ("&amp;", 1),
        ("&lt;", 2),
        ("&gt;", 3),
        ("&quot;", 4),
        ("&apos;", 5),
        ("&", 5),
        ("&#65;", 5 + 2 + 1),
        ("&#x41;", 5 + 2 + 1),
        ("&#x0000000041;", 5 + 10 + 1),
        ("&#;", 5 + 1),
        ("&#65", 5 + 2 + 1),
        ("&#6A5;", 5 + 1 + 1),
        ("a&amp;b&amp;c", 2),
        ("no reference", 0),
    ] {
        assert_eq!(steps_of(text), steps, "{text}");
    }
}
