//! `cargo fuzz run svg_read`: bytes as an SVG document, as the body of one, or as a recipe of elements that collide on purpose (ids,
//! copies, gradients, clips, styles, transforms and path data with numbers at the edges), read with the real limits and with small ones
//! (CLIP.SVG).
//!
//! How the input is read, and the properties it is held to, are the library's (`src/lib.rs`), which the reader's tests include: no panic,
//! no hang, the work never past its budgets, the same answer twice, and a drawing whose shapes have unique ids and finite numbers.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| diacraft_svg_fuzz::check(data));
