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
