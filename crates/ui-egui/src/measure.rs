//! What a number field of a pane takes and shows: lengths with units, angles, and the arithmetic between them. The engine owns it (`diacraft_engine::lengths`):
//! the rules and the tests are there, and the window reads its fields through these names.

pub use diacraft_engine::lengths::{MAX_CHARS, angle_text, length_text, number_text, parse_angle, parse_length};
