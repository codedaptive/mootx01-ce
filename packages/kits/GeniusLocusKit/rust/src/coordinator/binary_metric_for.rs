//! `binary_metric_for`: Resolve a shape's binary-lane metric.

use super::*;

/// Resolve a shape's binary-lane metric. Unknown values degrade
/// to Hamming per the shape contract.
pub(crate) fn binary_metric_for(shape: Option<&RecallShape>) -> synapsekit::engine::metric::DenseMetric {
    match shape.map(|s| s.binary_metric.as_str()) {
        Some("jaccard") => synapsekit::engine::metric::DenseMetric::JACCARD,
        _ => synapsekit::engine::metric::DenseMetric::HAMMING,
    }
}
