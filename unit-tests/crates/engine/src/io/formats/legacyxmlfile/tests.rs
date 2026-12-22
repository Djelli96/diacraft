use super::*;

#[test]
fn a_name_is_one_of_the_three_types_in_any_case() {
    for (name, want) in [("a.vdx", Some("vdx")), ("b/a.VSX", Some("vsx")), ("a.b.Vtx", Some("vtx")), ("a.xml", None), ("vdx", None), ("a.vsd", None)]
    {
        assert_eq!(extension_of(Path::new(name)), want, "{name}");
    }
}

#[test]
fn a_named_file_is_ours_only_when_it_starts_as_xml() {
    let named = Path::new("a.vdx");
    for xml in [&b"<nonsense/>"[..], b" \r\n<a", &[0xEF, 0xBB, 0xBF, b'<'], &[0xFF, 0xFE, b'<', 0], &[0xFE, 0xFF, 0, b'<']] {
        assert!(is_ours(named, xml), "{xml:02x?}");
        assert!(!is_ours(Path::new("a.xml"), xml));
    }
    for other in [&b""[..], b"PK\x03\x04", &[0xD0, 0xCF, 0x11, 0xE0]] {
        assert!(!is_ours(named, other), "{other:02x?}");
    }
}

#[test]
fn a_refusal_for_memory_beside_what_is_open_is_no_fault_of_the_file() {
    let held = HeldMemory { drawing: 700, stencils: 30, process: 900 };
    assert_eq!(problem(&Error::NoRoom, &held), OpenProblem::OutOfMemory);
    assert!(refused(&Error::NoRoom, &held, 0).starts_with("not enough memory beside what is open (too_much_memory)"));
    assert_eq!(problem(&Error::NoRoom, &HeldMemory::default()), OpenProblem::TooBig);
    assert!(refused(&Error::TooMuch { what: "shapes", most: 5 }, &held, 0).contains("more than 5 shapes"));
}
