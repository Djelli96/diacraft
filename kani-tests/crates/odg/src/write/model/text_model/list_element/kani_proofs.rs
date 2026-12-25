//! Kani proofs of a list or an item as it is written: each child that holds no paragraph once, and where it stood ([`ListElement::next_child`], [`ListElement::close`]).
//!
//! Each proof is of one step from **any** state, so together they hold for any number of paragraphs: what a step does not write stays as it was for the next, and the end writes what is left.

use std::mem::ManuallyDrop;

use super::*;

/// An element of two children, `a` and `b`, with the counts `before` them, of which `written` children that hold a paragraph are written.
fn two_children(before: [usize; 2], written: usize) -> ListElement {
    let [a, b] = before;
    let tags = Tags { open: String::new(), close: "/".to_owned() };
    ListElement { tags, beside: VecDeque::from([(a, "a".to_owned()), (b, "b".to_owned())]), written }
}

/// [`ListElement::next_child`] for **any** counts before two children, sorted or not, and **any** number written: the children whose turn it is are written, in their order, and **the others stay as they
/// were**. The first has its turn when its count is not past the number written, the second when both counts are not: it never comes ahead of the first. One more child is written then.
#[kani::proof]
#[kani::unwind(4)]
fn the_children_whose_turn_it_is_are_written_and_the_others_stay_for_the_next() {
    let (before, written): ([usize; 2], usize) = (kani::any(), kani::any());
    let mut element = ManuallyDrop::new(two_children(before, written));
    let mut out = ManuallyDrop::new(String::with_capacity(8));
    element.next_child(&mut out);
    let turns = if before[0] > written {
        0
    } else if before[1] > written {
        1
    } else {
        2
    };
    assert!(out.len() == turns && element.beside.len() == 2 - turns);
    let bytes = out.as_bytes();
    assert!(turns < 1 || bytes[0] == b'a');
    assert!(turns < 2 || bytes[1] == b'b');
    if let Some((count, text)) = element.beside.back() {
        assert!(*count == before[1] && text.as_bytes() == b"b");
    }
    if let (0, Some((count, text))) = (turns, element.beside.front()) {
        assert!(*count == before[0] && text.as_bytes() == b"a");
    }
    assert!(element.written == written.saturating_add(1));
    kani::cover!(turns == 0, "a child that comes later");
    kani::cover!((turns == 1) & (before[1] == usize::MAX), "a count past every child");
    kani::cover!((turns == 2) & (before[1] < before[0]), "a second child with a smaller count than the first");
}

/// [`ListElement::close`] for **any** counts and **any** number written: every child that is left is written, in order, also one whose count is past the children written, and then the end of the element.
#[kani::proof]
#[kani::unwind(4)]
fn what_is_left_of_an_element_is_written_before_its_end() {
    let element = two_children(kani::any(), kani::any());
    let mut out = ManuallyDrop::new(String::with_capacity(8));
    element.close(&mut out);
    assert!(out.as_bytes() == b"ab/");
    kani::cover!(out.len() == 3, "the end");
}
