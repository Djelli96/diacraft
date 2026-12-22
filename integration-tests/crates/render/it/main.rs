//! The render crate's integration tests: one binary, each file a module (AGENTS.md: one test binary per crate).
//!
//! Every test builds a small document in code with the testkit, draws it, and asserts **pixels**: the colour at a place, named in paper
//! inches. Each names the wrong picture it catches (the vectors
//!). No reference image from the reference app is
//! used, and no test depends on a font the machine has: text tests use the bundled faces, and assert only where ink is.
