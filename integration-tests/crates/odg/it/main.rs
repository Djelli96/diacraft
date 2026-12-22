//! The `odg` crate's integration tests: one binary, each file a module (AGENTS.md: one test binary per crate).
//!
//! Every input is built in code, by hand from the OASIS ODF standard and from (its vectors carry their
//! id): honest packages through the container's writer (`build.rs`), and hostile ones that no honest writer makes through a ZIP writer of
//! the tests' own (`zipbuild.rs`). No file made by any other program is read. Tests may unwrap and panic: a failing assertion is the point
//! of a test.
/// resident size of the process does not show: a vector's room that nothing has touched is not resident, and what is resident depends on the platform's
/// allocator. Every call goes on to the system's allocator unchanged (`realloc` and `alloc_zeroed` too), so the tests that measure the process measure what
/// they did before.
#[global_allocator]
static GLOBAL: &stats_alloc::StatsAlloc<std::alloc::System> = &stats_alloc::INSTRUMENTED_SYSTEM;
