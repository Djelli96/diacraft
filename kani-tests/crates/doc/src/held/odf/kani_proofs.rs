//! Kani proofs of the node that stands in a held list or item for the children that were read ([`read_here`], [`count_read_here`]).

use std::mem::ManuallyDrop;

use super::*;

macro_rules! a_count_comes_back {
    ($($name:ident: $from:literal, $to:literal),* $(,)?) => {
        $(
            /// [`count_read_here`] of what [`read_here`] makes, for **every** count in this range: the count itself, so a child held beside the paragraphs comes back after as many of them as it stood
            /// after.
            #[kani::proof]
            #[kani::unwind(15)] // the thirteen letters of the instruction's name, compared one by one
            fn $name() {
                let count: u16 = kani::any();
                kani::assume(($from..=$to).contains(&count));
                let count = usize::from(count);
                // A node is dropped by glue that calls itself.
                let node = ManuallyDrop::new(read_here(count));
                let got = count_read_here(&node);
                assert!(got == Some(count));
                kani::cover!(got == Some($from), "the first count");
                kani::cover!(got == Some($to), "the last count");
            }
        )*
    };
}

a_count_comes_back! {
    a_count_of_up_to_three_digits_is_read_back_as_the_same_count: 0, 999,
    a_count_of_four_digits_is_read_back_as_the_same_count: 1_000, 9_999,
    a_count_of_five_digits_is_read_back_as_the_same_count: 10_000, 65_535,
}

/// [`count_read_here`] of a node that [`read_here`] did not make: none, though it says a number. A child of the file's own is never taken for a count, and so is never lost.
#[kani::proof]
#[kani::unwind(15)]
fn a_node_of_the_file_that_says_a_number_is_no_count_of_children_read() {
    let three = || Arc::<str>::from("3");
    let nodes = ManuallyDrop::new([
        RawNode::Text(three()),
        RawNode::Comment(three()),
        RawNode::Pi { target: Arc::from("diacraft-seen"), data: three() },
        RawNode::Pi { target: Arc::from("diacraft"), data: three() },
    ]);
    for node in nodes.iter() {
        assert!(count_read_here(node).is_none());
    }
    kani::cover!(nodes.len() == 4, "all four");
}
