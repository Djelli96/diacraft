use super::*;

#[test]
fn a_colour_goes_to_hsl_and_back_within_a_step() {
    for rgb in [Rgb(0, 0, 0), Rgb(255, 255, 255), Rgb(255, 0, 0), Rgb(0x3C, 0x78, 0xD8), Rgb(12, 200, 99), Rgb(128, 128, 128), Rgb(1, 2, 3)] {
        let (h, s, l) = rgb_to_hsl(rgb);
        let back = hsl_to_rgb(h, s, l);
        for (a, b) in [(rgb.0, back.0), (rgb.1, back.1), (rgb.2, back.2)] {
            assert!(a.abs_diff(b) <= 1, "{rgb:?} came back {back:?}");
        }
    }
    assert_eq!(hsl_to_rgb(0.0, 1.0, 0.5), Rgb(255, 0, 0));
    assert_eq!(hsl_to_rgb(120.0, 1.0, 0.5), Rgb(0, 255, 0));
    assert_eq!(hsl_to_rgb(240.0, 1.0, 0.5), Rgb(0, 0, 255));
    assert_eq!(hsl_to_rgb(f64::NAN, 2.0, -1.0), Rgb(0, 0, 0), "a number that is none is a colour, and the numbers are held to their ranges");
    assert_eq!(hsl_to_rgb(720.0, 1.0, 0.5), Rgb(255, 0, 0));
}

#[test]
fn the_standard_grid_is_a_row_of_greys_and_six_rows_of_twelve_hues() {
    let cells = standard_cells();
    assert_eq!(cells.len(), STANDARD_COLUMNS * 7);
    assert_eq!(cells[0], Rgb(255, 255, 255));
    assert_eq!(cells[STANDARD_COLUMNS - 1], Rgb(0, 0, 0));
    let mut sorted = cells.clone();
    sorted.sort_by_key(|c| (c.0, c.1, c.2));
    sorted.dedup();
    assert_eq!(sorted.len(), cells.len(), "every cell is a colour of its own");
}

#[test]
fn a_target_names_its_command_and_key() {
    assert_eq!(command_for("fill"), Some(("format.shape", "fill")));
    assert_eq!(command_for("color"), Some(("format.text", "color")));
    assert_eq!(command_for("shadow_color"), Some(("format.shadow", "shadow_color")));
    assert_eq!(command_for("nope"), None);
}
