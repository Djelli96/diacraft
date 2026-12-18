# Code conventions

Each kind of code has one place. Each module holds one concept. Functions and files stay small, and every exception gives its reason.

These rules are for the code you add. Do not move or reformat existing code for them: 0.3.0 does that for the whole repository ([roadmap](../ROADMAP.md)). [`AGENTS.md`](../AGENTS.md) holds the rules that come first, such as "Never crash" and the crate layers.

## 1. Where code lives

| Kind | Lives in | Declared by |
|---|---|---|
| Logic | `src/<concept>.rs`, plus `src/<concept>/` when it grows | `mod <concept>;` |
| Unit tests | `src/<concept>/tests.rs` | the last lines of `<concept>.rs`: `#[cfg(test)] mod tests;` |
| Many unit tests | `src/<concept>/tests/<topic>.rs` | `tests.rs` declares the topics |
| Kani harnesses | `src/<concept>/kani_proofs.rs` | `#[cfg(kani)] mod kani_proofs;`, after the tests line |
| Tests of the public API | `tests/it/<concept>.rs`, flat | `tests/it/main.rs` (one test binary per crate) |
| Helpers for the crate's unit tests | `src/test_support.rs` | `#[cfg(test)] mod test_support;` at the crate root |
| Helpers that other crates' tests need too | the same `src/test_support.rs`, made `pub` | `#[cfg(any(test, feature = "test-support"))] pub mod test_support;` |
| Helpers for the crate's integration tests | `tests/it/support.rs`, plus `tests/it/support/` when it grows | `tests/it/main.rs` |
| Builders of documents and packages for many crates' tests | `crates/testkit`, a dev-dependency only | |
| Fixture files | `tests/fixtures/<format>/`: small, and written by hand or by our code | |
| Seeds that proptest keeps | beside the test file they belong to | |
| Fuzz targets | `fuzz/fuzz_targets/<entry>.rs` in the crate's folder, a separate cargo workspace | `fuzz/Cargo.toml` |
| Generated data | `src/<concept>/data/` (section 8) | |

**A logic file holds no test code.** Its only test lines are the two declarations, `#[cfg(test)] mod tests;` and `#[cfg(kani)] mod kani_proofs;`. Add no `#[cfg(test)]` function, field or import beside the logic.

**Unit tests go in the sibling `tests.rs`, not in the crate's `tests/` folder.** The sibling module sees the module's private items, so nothing becomes public for a test. The `tests/` folder is for public behaviour. When a file already has an inline `mod tests { }` block, add your tests to that block.

**Test files are named `tests.rs` or sit in a `tests/` folder.** Code scanning and the tests that scan the source find test code by these names. Do not add a `foo_tests.rs`.

**A Kani harness file sits beside the module it proves.** It then sees the module's private items. A harness declared from the crate root sees only `pub(crate)` items. `cargo xtask kani` finds a crate by its `src/kani_proofs.rs`, so a crate with harnesses keeps that file too.

**A helper that takes a `Session` stays out of `testkit`.** `testkit` depends on the engine. In the engine's own unit tests it would bring a second copy of the engine, whose types differ. Put such a helper in `src/test_support.rs` or `tests/it/support.rs`.

## 2. One concept, one module

- A concept is one noun: a type and its operations, one format part, one command group, one algorithm.
- The first line of the `//!` doc names the concept in one sentence. If the sentence needs "and", split the module.
- A concept that outgrows one file becomes `<concept>.rs` (types, `pub use`, short docs) plus `<concept>/<part>.rs`.
- Write `<concept>.rs` beside `<concept>/`, not a new `mod.rs`.
- Do not name a module `util`, `helpers`, `misc`, `common` or `shared`. Name the job it does.
- A large table lives in a separate file (`<concept>/table.rs`), with no logic beside it.
- A format crate keeps `read/` and `write/` at the top, with concept folders inside.

**Reuse before you write.** A helper that two crates need lives once, in the lowest layer both use (`cargo xtask layers`). Never copy it. These are the first places to look:

| Job | Where |
|---|---|
| Parameters of an engine command (`optional_bool`, `optional_number`, `page_for`, `units_per_inch`) | `crates/engine/src/cmd/params.rs` |
| Units and lengths | `diacraft_units` |
| A colour from and to hex | `diacraft_color` (`from_hex`, `hex`) |
| Seeded random numbers | `diacraft_doc::splitmix64` |
| Documents and packages for tests | `diacraft_testkit` |

## 3. Size

| What | Limit |
|---|---|
| Function | 80 lines |
| Logic file | 600 lines |
| Test file | 1,000 lines |
| `.rs` files directly in one `src/` folder | 25 |
| Arguments of a function | 7 (use a parameter struct beyond that) |

- Split a long function by its phases: one private function per phase, called in order.
- When your change takes an existing function past 80 lines, put the part you add in a separate function.
- When a `src/` folder already holds 25 files, group the new files of one concept in a subfolder. `tests/it/` stays flat.
- A command table (`fn specs()`, a list of `cmd!` rows) may pass 80 lines. Generated files and data files have no limit.

## 4. Lint allowances

- Every allowance gives its reason: `#[expect(lint, reason = "...")]`. Unlike `allow`, `expect` fails the check when it is no longer needed. Keep `allow` for code that only one feature set leaves unused, under `cfg_attr`.
- Inside `#[cfg(test)]` code, add no allowance for `unwrap_used`, `expect_used` or `panic`: `clippy.toml` already allows them there.
- The binary of the integration tests keeps one inner `#![allow]` in `tests/it/main.rs`, because its helper functions are not `cfg(test)` code.
- Add no `dead_code` allowance in logic. Use the item or delete it.
- Handwritten code names a mathematical constant (`std::f64::consts::PI`). In generated code the generator writes the `approx_constant` allowance into the file's header.

## 5. Visibility

- Use the narrowest visibility the logic needs. An item that another module of the crate uses is `pub(crate)`.
- Never widen visibility for a test. The sibling `tests.rs` sees private items.
- Tests of other crates reach internals only through the crate's `test_support` module. Do not write `#[doc(hidden)] pub` for a test.

## 6. Names

- A module or file is the snake_case noun of its concept (`label`, `page_index`), or a verb when it is one operation (`flatten`, `recalc`).
- A test or a Kani harness is a sentence that says the behaviour (`a_locked_shape_ignores_a_move`).
- No name holds the id of a task, an issue or a decision.

## 7. Comments

- `//!` at the top of a module: the concept in one sentence, then at most 10 lines. Longer detail goes to `docs/`.
- `///` on each public item: the first sentence says what it is or does.
- Say why, not what the next line does.
- Leave out history ("since", "older builds", "used to") and the ids of tasks and decisions. Git keeps history; a comment gives the reason in words.

## 8. Data and generated code

- A generated file starts with `// @generated by <tool>; do not edit.` and lives in the `data/` folder of its module.
- Its generator is in the repository. The `xtask` command that writes the file can also check it (`--check`).
- Test vectors that are only data are a TSV file, read with `include_str!`.
- An `include_str!` or `include_bytes!` of a file outside the module's folder uses `concat!(env!("CARGO_MANIFEST_DIR"), ...)`, so that moving the module does not change the path.
- A test never parses its own source file.

## 9. What is checked

| Check | What it holds |
|---|---|
| `cargo fmt --check` | the layout of the code |
| `cargo clippy --workspace --all-targets -- -D warnings` | at most 7 arguments, the cap on a function's complexity (`clippy.toml`), no `expect` that is not needed, and the lints of "Never crash" |
| `cargo xtask layers` | which crate may use which |
| `cargo xtask kani` | each crate's `src/kani_proofs.rs` is declared, and every harness passes |

Whoever writes or reviews a change checks the rest by reading.

## 10. What 0.3.0 adds

0.3.0 brings existing code to these rules. It also adds the following, so do not build them in another change:

- checks of the sizes in section 3 and of the places in section 1, as `xtask` commands and clippy lints;
- lints for casts that can lose digits or a sign, and for an allowance with no reason;
- `crates/testkit-base`, for test helpers that need no DiaCraft type;
- a `solutions/` folder in the engine for its solution features: schedules, shape reports, the garden, the electrical panel and floor plans;
- a separate crate for the tables of the built-in stencils, and a command that writes those tables.
