//! Exact-test isolation for lib tests: the shared hang backstop and the
//! child runners.

mod hang_backstop;
#[cfg(test)]
mod run_in_child;
mod run_test_child;

pub use hang_backstop::HANG_BACKSTOP;
#[cfg(test)]
pub(crate) use run_in_child::run_in_child;
pub use run_test_child::run_test_child;
