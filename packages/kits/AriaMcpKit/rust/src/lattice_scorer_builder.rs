//! Optional filing review over the installed classifier package.

mod build;
#[cfg(all(feature="native-classifier", any(test, feature="test-seams")))]
mod build_for_tests;
#[cfg(all(feature="native-classifier", any(test, feature="test-seams")))]
mod build_in_process_for_tests;
#[cfg(feature="native-classifier")]
mod build_with;

pub(crate) use build::build;
#[cfg(all(feature="native-classifier", any(test, feature="test-seams")))]
pub use build_for_tests::build_for_tests;
#[cfg(all(feature="native-classifier", any(test, feature="test-seams")))]
pub use build_in_process_for_tests::build_in_process_for_tests;
#[cfg(feature="native-classifier")]
pub(crate) use build_with::build_with;
