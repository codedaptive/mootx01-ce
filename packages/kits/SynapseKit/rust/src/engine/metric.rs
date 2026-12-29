//! DenseMetric — umbrella metric enum for binary and float dense lanes.
//!
//! Both metric families are owned by SynapseKit: dense-embedding distance
//! is a SynapseKit concern.
//!
//! The conformance contract: binary paths (BinaryMetric) run integer-only
//! arithmetic, and the shared conformance vectors require bit-identical
//! results on every backend.

mod binary_metric;
mod dense_metric;
mod float_metric;
#[cfg(test)]
mod tests;

pub use binary_metric::BinaryMetric;
pub use dense_metric::DenseMetric;
pub use float_metric::FloatMetric;
