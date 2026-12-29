//! The persisted span-row content version. This is FNV-1a 64 over UTF-8
//! because existing rows carry that identity.

mod requires_repair;
#[allow(clippy::module_inception)]
mod span_content_version;
mod span_text;
#[cfg(test)]
mod requires_repair_tests;
#[cfg(test)]
mod span_content_version_tests;
#[cfg(test)]
mod span_text_tests;

pub use requires_repair::requires_repair;
pub use span_content_version::span_content_version;
pub use span_text::span_text;
