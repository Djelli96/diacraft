//! Where a label's letters stand, and what its text element costs (CodeRabbit s3-07 #1, #2, #6, #11).

use crate::read_support::*;

fn square(body: &str) -> String {
    drawing(4.0, 4.0, body)
}

/// The pins of the shapes at the top.
fn pins(body: &str) -> Vec<(f64, f64)> {
    top(&ok(&square(body))).iter().map(|s| (num(&s.sheet, "PinX"), num(&s.sheet, "PinY"))).collect()
}

/// Both bodies make one label each, at the same place.
#[track_caller]
fn same_place(got: &str, want: &str) {
    let (g, w) = (pins(got), pins(want));
    assert_eq!((g.len(), w.len()), (1, 1), "{got}");
    close(g[0].0, w[0].0, got);
    close(g[0].1, w[0].1, got);
}

#[test]
fn a_spans_dx_or_dy_of_zero_replaces_the_texts() {
    let none = "<text y=\"50\" font-size=\"10\"><tspan>A</tspan></text>";
    same_place("<text y=\"50\" font-size=\"10\" dx=\"20\"><tspan dx=\"0\">A</tspan></text>", none);
    same_place("<text y=\"50\" font-size=\"10\" dy=\"20\"><tspan dy=\"0\">A</tspan></text>", none);
    // The control: a span that says nothing of them keeps the text's (20 units are 0.2 inch).
    let moved = pins("<text y=\"50\" font-size=\"10\" dx=\"20\"><tspan>A</tspan></text>");
    close(moved[0].0 - pins(none)[0].0, 0.2, "moved by the text's dx");
}

#[test]
fn a_span_with_no_letters_gives_no_place_to_the_letters_after_it() {
    let plain = "<text x=\"10\" y=\"50\" font-size=\"10\">A</text>";
    for spans in
        ["<tspan x=\"70\"/>", "<tspan x=\"70\" y=\"90\"></tspan>", "<tspan dx=\"30\" dy=\"30\"/>", "<tspan x=\"70\"><tspan x=\"80\"/></tspan>"]
    {
        same_place(&format!("<text x=\"10\" y=\"50\" font-size=\"10\">{spans}A</text>"), plain);
    }
    // The control: a span with letters of its own does take its place.
    let moved = pins("<text x=\"10\" y=\"50\" font-size=\"10\"><tspan x=\"70\">A</tspan></text>");
    close(moved[0].0 - pins(plain)[0].0, 0.6, "at its own x");
}

#[test]
fn a_mirrored_label_whose_first_line_shows_nothing_starts_at_the_next_one_in_the_mirrored_way() {
    // The top shape is the group the transform makes of the one label, so its pin is the label's place on the page.
    for flip in ["translate(0 400) scale(1 -1)", "translate(400 0) scale(-1 1)", "scale(1 1)"] {
        let lone = format!("<g transform=\"{flip}\"><text font-size=\"10\" x=\"50\" y=\"150\">B</text></g>");
        let led = format!(
            "<g transform=\"{flip}\"><text font-size=\"10\"><tspan x=\"50\" y=\"100\" fill=\"none\">a</tspan>\
             <tspan x=\"50\" y=\"150\">B</tspan></text></g>"
        );
        same_place(&led, &lone);
    }
}

#[test]
fn a_text_elements_title_is_looked_for_once_however_many_labels_it_makes() {
    let spans: String = (0..50).map(|i| format!("<tspan x=\"{}\" y=\"20\">a</tspan>", i * 7)).collect();
    let s = ok(&square(&format!("<text font-size=\"2\"><title>t</title>{spans}</text>")));
    // 51 children, looked at once for the title and once for the description, and not again for each of the 50 labels.
    assert!(s.work.alt_children <= 2 * 51, "{:?}", s.work);
}
