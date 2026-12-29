//! `CONFIGURATION_TEST_LOCK`, the one lock for tests that redirect estate configuration.

/// The lock a unit test in this crate takes before it redirects the estate
/// catalog's configuration directory or the `estate_adoption` legacy-base seam (`legacy_base_override`).
///
/// Both seams are process-global and `cargo test` runs the crate's tests
/// on many threads, so two modules guarding one global with two different
/// mutexes serialize against themselves and race each other. A second lock
/// on the same global lets db tests read another test's
/// scratch directory. One global, one lock.
#[cfg(any(test, feature = "test-support"))]
pub static CONFIGURATION_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
