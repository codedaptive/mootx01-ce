//! The crate's one integration-test program. When selected, each test re-runs
//! in a separate child process because the runtime's process-wide `STATE`
//! cannot be reset between tests.

mod owner_tests;
mod refusal_tests;
