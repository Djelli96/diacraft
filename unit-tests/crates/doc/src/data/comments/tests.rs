use super::*;

fn comment(id: u32, page: u32, shape: Option<u32>) -> Comment {
    Comment {
        id,
        parent: None,
        page,
        shape,
        author: 1,
        text: Arc::from("t"),
        date: Arc::from("d"),
        edit_date: None,
        done: false,
        raw: RawAttrs::new(),
    }
}

fn comments(list: Vec<Comment>) -> Comments {
    let author = CommentAuthor { id: 1, name: Arc::from("A"), initials: Arc::from("A"), raw: RawAttrs::new() };
    Comments::from_parts(None, RawAttrs::new(), vec![author], list).unwrap()
}

#[test]
fn threads_are_applied_where_both_comments_are_on_one_page_and_shape_and_nowhere_else() {
    let mut c = comments(vec![
        comment(1, 1, Some(4)),
        comment(2, 1, Some(4)),
        comment(3, 1, Some(5)),
        comment(4, 2, Some(4)),
        comment(5, 1, Some(4)),
        comment(6, 1, Some(4)),
    ]);
    // 2 answers 1 (made); 3 is on another shape; 4 is on another page; 9 is no comment; 5 and 6 answer each other (a reply is no comment answered); 1 answers itself.
    let made = c.apply_threads(&[(2, 1), (3, 1), (4, 1), (9, 1), (5, 6), (6, 5), (1, 1)]);
    assert_eq!(made, 1);
    let parents: Vec<Option<u32>> = c.iter().map(|x| x.parent).collect();
    assert_eq!(parents, [None, Some(1), None, None, None, None]);
    // A thread already made is not made again, nor answered.
    assert_eq!(c.apply_threads(&[(2, 1)]), 0);
    assert_eq!(c.apply_threads(&[(5, 2)]), 0, "a reply is no comment to answer");
    assert_eq!(c.apply_threads(&[]), 0);
}

#[test]
fn applying_threads_leaves_the_rest_of_the_list_shared() {
    let mut c = comments((1..=200).map(|id| comment(id, 1, None)).collect());
    let before = c.clone();
    assert_eq!(c.apply_threads(&[(200, 1)]), 1);
    assert_eq!(c.get(200).map(|x| x.parent), Some(Some(1)));
    assert_eq!(before.get(200).map(|x| x.parent), Some(None), "the older copy is as it was");
    assert_eq!(c.text_bytes(), before.text_bytes());
}
