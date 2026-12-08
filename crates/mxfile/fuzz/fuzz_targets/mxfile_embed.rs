//! `cargo fuzz run mxfile_embed`: bytes as an image that may hold a diagram: an SVG with a `content` attribute, a PNG with text chunks, or the bytes as they
//! are, read with the real limits and with small ones.
//!
//! How the input is read, and the properties it is held to, are the library's (`src/embed.rs`), which the reader's tests include: no panic, no hang, the work never past its
//! budget whether the read gives a drawing or a refusal, an image with no drawing declined and never anything else, and the same answer twice.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| diacraft_mxfile_fuzz::embed::check(data));
