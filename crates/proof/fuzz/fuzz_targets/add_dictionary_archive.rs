//! `cargo fuzz run add_dictionary_archive`: the pairs of an archive a person adds.
//!
//! How the input is read and the properties it is held to are the library's (`src/lib.rs`), which the crate's tests include.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| diacraft_proof_fuzz::add_dictionary_archive(data));
