//! `float_metric_for`: Resolve a shape's float-lane metric.

use super::*;

/// Resolve a shape's float-lane metric. Maps the string
/// selector on `RecallShape.float_metric` to a concrete `FloatMetric` value.
/// Unknown strings and `None` shapes both degrade to cosine per the shape
/// contract — a shape must degrade, never fail.
pub(crate) fn float_metric_for(shape: Option<&RecallShape>) -> synapsekit::engine::metric::FloatMetric {
    match shape.map(|s| s.float_metric.as_str()) {
        Some("l2") => synapsekit::engine::metric::FloatMetric::L2,
        Some("dot") => synapsekit::engine::metric::FloatMetric::Dot,
        _ => synapsekit::engine::metric::FloatMetric::Cosine,
    }
}
