//! `cargo xtask stats`: tests and lines of Rust per crate. A Kani harness file (`kani_proofs.rs`, behind `#[cfg(kani)]`) is no part of the
//! crate that ships and is not counted.

use std::path::Path;

#[derive(Default, Clone, Copy)]
struct Counts {
    files: usize,
    lines: usize,
    tests: usize,
    proptests: usize,
}

fn walk(dir: &Path, c: &mut Counts) {
            // Nested fuzz workspaces and build output are not part of the crate.
            if name != "target" && name != "fuzz" && !name.starts_with('.') {
                walk(&p, c);
            }
        } else if kind.is_file()
            && name.ends_with(".rs")
            && name != crate::kani::HARNESS_FILE
            && let Ok(s) = std::fs::read_to_string(&p)
        {
            c.files += 1;
            c.lines += s.lines().count();
            let (t, pt) = count_tests(&s);
            c.tests += t;
            c.proptests += pt;
        }
    }
}

/// The Rust files under `dir` that count as the crate's own, and their lines: nested fuzz workspaces, build output and Kani harness files are
    let mut c = Counts::default();
    walk(dir, &mut c);
pub fn run(_root: &Path, exact: bool) -> Result<(), String> {
        let mut c = Counts::default();
        walk(&dir, &mut c);
