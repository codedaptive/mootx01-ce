//! Explicit native LLMLingua activation. Descriptor creation reads installed
//! bytes and hashes but never loads the checkpoint.
//!
//! `build` has two cfg twins: with `native-recall-compression` it loads the
//! scorer through the process model runtime; without it an enabled request
//! stays visible as an unavailable scorer.
#[cfg(feature="native-recall-compression")]
mod build;
#[cfg(not(feature="native-recall-compression"))]
mod build_without_feature;
#[cfg(feature="native-recall-compression")]
mod build_with;
#[cfg(feature="native-recall-compression")]
mod configured;
mod ort_library_setting;
mod select_config;
mod unavailable;
mod unavailable_token_scorer;
mod unavailable_token_scorer_token_scorer;

// Shared by `tests` and the recall install test in rust/tests/integration
// (through `child_launch_test_seams`). Dev-only, not product API.
#[cfg(all(feature="native-recall-compression", any(test, feature="test-seams")))]
pub mod fixture_at;

#[cfg(all(test, feature="native-recall-compression"))]
mod tests;
#[cfg(test)]
mod policy_tests;

#[cfg(feature="native-recall-compression")]
pub use build::build;
#[cfg(not(feature="native-recall-compression"))]
pub use build_without_feature::build;
pub(crate) use ort_library_setting::ort_library_setting;
