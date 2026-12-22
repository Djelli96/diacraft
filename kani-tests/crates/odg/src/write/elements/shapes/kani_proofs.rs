/// `past_frame_point` (the rows `check_picture_glue` looks at) for **every** part a connection names, or none: a row of a frame's own glue point exactly for a part from
/// 104 up (the four below it, from 100, are the frame's four standard points; a part below 100 is no glue point), and then the part less 100. It never wraps.
#[kani::proof]
fn a_connection_names_a_frames_own_glue_point_exactly_from_part_one_hundred_and_four() {
    let part: Option<u32> = kani::any();
    let got = past_frame_point(part);
    match part {
        Some(p) if p >= 104 => {
            assert!(got == Some(p - 100));
        }
        _ => {
            assert!(got.is_none());
        }
    }
    kani::cover!(got == Some(4), "the first glue point of the frame's own");
}

#[kani::proof]
#[kani::unwind(1)]
fn centered_padding_fits_and_recovers_the_signed_offset() {

    let offset = f64::from_bits(kani::any());
    let width = f64::from_bits(kani::any());
    let padding = centered_padding(offset, width);

    // same compares the doubled offset with zero. Solve 2|offset| <= t * (1 + 2|offset|)
    // for the last ignored magnitude. Check that boundary against the actual rounded comparison.
    let last_ignored = 0.5 * (TOLERANCE / (1.0 - TOLERANCE));
    let span = 2.0 * offset.abs();
    assert_eq!(padding.is_some(), width.is_finite() && span < width && offset.abs() > last_ignored);

    if let Some([left, right]) = padding {
        assert!(left.is_finite() && left >= 0.0);
        assert!(right.is_finite() && right >= 0.0);
        assert!(width.is_finite() && left + right < width);
        assert_eq!(left > 0.0, offset > 0.0);
        assert_eq!(right > 0.0, offset < 0.0);
        // One inset is zero. Doubling a finite offset that fits and halving it again are exact in binary.
        assert_eq!(((left - right) * 0.5).to_bits(), offset.to_bits());
    }

    kani::cover!(padding.is_some() && offset == 6.0 / 25.4, "the observed +6 mm offset fits");
    kani::cover!(padding.is_some() && offset < 0.0, "a negative offset fits");
    kani::cover!(offset.abs() == last_ignored && span < width && padding.is_none(), "the tolerance boundary is inclusive");
    kani::cover!(offset.abs() == last_ignored.next_up() && padding.is_some(), "one ulp beyond the tolerance fits");
    kani::cover!(width == span && offset > last_ignored && padding.is_none(), "padding that fills the width is rejected");
    kani::cover!(offset.is_finite() && span.is_infinite() && width == f64::MAX && padding.is_none(), "doubling overflows");
}

