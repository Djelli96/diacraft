//! `cargo fuzz run emf_write`: bytes as a recipe of the calls the walk of a page makes on the EMF writer (fills, lines, clips, gradients,
//! pictures and text runs, with numbers at the edges), in an area and under a byte cap the recipe picks (CLIP.EMF).
//!
//! How the input is read, and the properties it is held to, are the library's (`src/lib.rs`), which the writer's tests include: no panic, no
//! hang, a picture refused whole in words or one whose bytes are whole records within the cap and read back by DiaCraft's metafile reader
//! with no cap reached, and the same bytes twice.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| diacraft_emf_fuzz::check(data));
