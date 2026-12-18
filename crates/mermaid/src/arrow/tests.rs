use super::{Mark, Opening, Stroke, agree, find_closing, opening};

fn whole(text: &str) -> (Stroke, Option<Mark>, Option<Mark>, usize) {
    match opening(text.as_bytes()) {
        Some((Opening::Whole { stroke, begin, end }, length)) => (stroke, begin, end, length),
        other => panic!("{text}: {other:?}"),
    }
}

#[test]
fn a_whole_link_has_its_stroke_and_its_marks_whatever_its_length() {
    use Mark::{Circle, Cross, Point};
    for (text, stroke, begin, end) in [
        ("---", Stroke::Normal, None, None),
        ("-----", Stroke::Normal, None, None),
        ("-->", Stroke::Normal, None, Some(Point)),
        ("---->", Stroke::Normal, None, Some(Point)),
        ("--o", Stroke::Normal, None, Some(Circle)),
        ("--x", Stroke::Normal, None, Some(Cross)),
        ("<-->", Stroke::Normal, Some(Point), Some(Point)),
        ("o--o", Stroke::Normal, Some(Circle), Some(Circle)),
        ("x--x", Stroke::Normal, Some(Cross), Some(Cross)),
        ("===", Stroke::Thick, None, None),
        ("===>", Stroke::Thick, None, Some(Point)),
        ("<==>", Stroke::Thick, Some(Point), Some(Point)),
        ("-.-", Stroke::Dotted, None, None),
        ("-.->", Stroke::Dotted, None, Some(Point)),
        ("-..-", Stroke::Dotted, None, None),
        ("-...-x", Stroke::Dotted, None, Some(Cross)),
        ("<-.->", Stroke::Dotted, Some(Point), Some(Point)),
        ("~~~", Stroke::Invisible, None, None),
        ("~~~~~", Stroke::Invisible, None, None),
    ] {
        assert_eq!(whole(text), (stroke, begin, end, text.len()), "{text}");
        assert_eq!(whole(&format!("{text} B")), (stroke, begin, end, text.len()), "{text}, with a node after it");
    }
}

#[test]
fn a_letter_right_after_three_dashes_is_a_mark_and_after_a_blank_a_node() {
    assert_eq!(whole("---oB"), (Stroke::Normal, None, Some(Mark::Circle), 4));
    assert_eq!(whole("---xB"), (Stroke::Normal, None, Some(Mark::Cross), 4));
    assert_eq!(whole("--- oB"), (Stroke::Normal, None, None, 3));
}

#[test]
fn two_of_a_line_and_anything_else_start_a_text() {
    for (text, stroke, begin) in [
        ("-- yes -->", Stroke::Normal, None),
        ("--yes-->", Stroke::Normal, None),
        ("== big ==>", Stroke::Thick, None),
        ("-. maybe .->", Stroke::Dotted, None),
        ("-.maybe.->", Stroke::Dotted, None),
        ("<-- both -->", Stroke::Normal, Some(Mark::Point)),
        ("x-- both --x", Stroke::Normal, Some(Mark::Cross)),
    ] {
        assert_eq!(opening(text.as_bytes()), Some((Opening::BeforeText { stroke, begin }, 2 + usize::from(begin.is_some()))), "{text}");
    }
}

#[test]
fn what_is_no_link_is_none() {
    for text in ["", "-", "->", "->>", "- -", "=", "=>", "~~", "~", "<", "<-", "<a", "o", "x", "oa", ">--", "B", "&", "é--"] {
        assert_eq!(opening(text.as_bytes()), None, "{text}");
    }
}

#[test]
fn a_mark_where_a_link_begins_goes_with_the_same_one_at_its_end() {
    let marks = [None, Some(Mark::Point), Some(Mark::Circle), Some(Mark::Cross)];
    for begin in marks {
        for end in marks {
            assert_eq!(agree(begin, end), begin.is_none() || begin == end);
        }
    }
}

#[test]
fn the_text_of_a_link_ends_at_the_next_part_of_the_same_stroke() {
    for (text, stroke, place, end) in [
        ("yes --> B", Stroke::Normal, 4, (Some(Mark::Point), 3)),
        ("a-b - c ---> B", Stroke::Normal, 8, (Some(Mark::Point), 4)),
        ("plain --- B", Stroke::Normal, 6, (None, 3)),
        ("a == b --> B", Stroke::Normal, 7, (Some(Mark::Point), 3)),
        ("a -- b ==x B", Stroke::Thick, 7, (Some(Mark::Cross), 3)),
        ("v1.2 ... .-> B", Stroke::Dotted, 9, (Some(Mark::Point), 3)),
        ("a-b -.- B", Stroke::Dotted, 4, (None, 3)),
    ] {
        assert_eq!(find_closing(text, stroke), Some((place, end)), "{text}");
    }
}

#[test]
fn a_text_with_no_end_on_its_line_is_none() {
    for text in ["yes", "yes -- B", "yes\n--> B", "say \"no\" --> B", "yes ==> B"] {
        assert_eq!(find_closing(text, Stroke::Normal), None, "{text}");
    }
    let dots = "x".to_owned() + &".".repeat(200_000);
    assert_eq!(find_closing(&dots, Stroke::Dotted), None, "a run of dots is passed at once");
}
