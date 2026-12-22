//! `cargo xtask test`: the workspace tests need cargo-nextest, which gives each test its own process.

use xtask::require_nextest;

/// Without cargo-nextest the step fails, names the tool and its install line, and runs no test: a single-process
/// `cargo test` of the engine's integration binary fails the stencil tests that share one process.
#[test]
fn the_test_step_refuses_without_cargo_nextest_and_runs_nothing() {
    let err = require_nextest(false, || panic!("the tests must not run without cargo-nextest")).unwrap_err();
    assert!(err.contains("cargo-nextest"), "{err}");
    assert!(err.contains("cargo install cargo-nextest --locked --version 0.9.152"), "{err}");
}

#[test]
fn the_test_step_runs_the_tests_when_nextest_is_there() {
    assert_eq!(require_nextest(true, || Ok(())), Ok(()));
    assert_eq!(require_nextest(true, || Err("1 test failed".into())), Err("1 test failed".to_string()));
}
