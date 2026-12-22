use super::super::board::line_of;
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harness of where a data bar's value stands round its drawing ([`arrange`]), `a_hidden_label_leaves_the_value_inside_the_cell`: the
    //! label hidden, and the six places of the value walked one by one: a drawing that grows or not, its width 60 or 0 and height 20, alone or with 26 units at its right for
    //! words inside (as the ratings give it), letters of 8 or 36 points on one or two lines. Then the label and the value are placed exactly when not hidden, the
    //! drawing, the label and the value lie inside the cell, exactly, with no allowance, and the label and the value do not overlap. An exact binary64 model over
    //! more picks (widths 60, 13.3 and 0, heights 20 and 7.7, 8, 10.5 and 36 points: 31,104 cases) finds no case short by any rounding.
    //!
    //! This is the one smaller retry of the first form, which picked the value's place as well (any of six) and took more sizes: CBMC ran out of memory (20 GB) for a
    //! hidden label and for a label at the left, as the lists of words on each side then have a symbolic length.
    //!
    //! **Proved, then taken out:** the same law with the label at the left, right, top, bottom or inside (one harness each, the value at each of the six places):
    //! 304 s, 307 s, 255 s, 319 s and 329 s alone, over the 200 s a harness is kept at (`cargo xtask kani` gives each 300 s at `-j 4`). Their macro lines were:
    //! `the_words_stand_round_the_drawing!(a_label_at_the_left_and_the_value_lie_inside_the_cell_apart, Side::Left)`, and likewise for `right`, `top`, `bottom`
    //! and `a_label_inside_and_the_value_lie_inside_the_cell_apart` with `Side::Interior`. The unit test `every_place_of_two_words_lies_inside_the_cell_and_apart`
    //! checks every pair of places at one size.
    the_words_stand_round_the_drawing!(a_hidden_label_leaves_the_value_inside_the_cell, Side::Hidden);
}
