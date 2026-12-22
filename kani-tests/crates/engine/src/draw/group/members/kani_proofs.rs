//! The path of a member.
use super::*;

/// `place` and `up` for **every** path of up to three places: the place is the last of the path (`usize::MAX` for the page's own list, an empty path), and the list
/// that holds it is the path without its last place (none for an empty path). Never a panic.
#[kani::proof]
#[kani::unwind(5)]
fn a_members_place_is_its_paths_last_and_its_list_is_the_rest() {
    let path: [u32; 3] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= 3);
    let path = &path[..len];
    let (at, list) = (place(path), up(path));
    match path.last() {
        Some(last) => {
            assert!(at == *last as usize);
            // The same place in memory and the same length: the list is that part of the path itself.
            assert!(core::ptr::eq(list, &path[..len - 1]));
        }
        None => {
            assert!(at == usize::MAX);
            assert!(list.is_empty());
        }
    }
    kani::cover!(len == 0, "the page's list");
    kani::cover!(len == 3, "a member two groups down");
}
