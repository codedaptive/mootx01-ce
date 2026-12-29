//! `FloatMetric`: the float-lane distance metric.

/// Float distance metric for float32 / int8 vector lanes. SynapseKit-owned
/// persistence-kit carries no vector-distance type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FloatMetric {
    /// 1 − dot(a,b) / (‖a‖ ‖b‖).
    Cosine,
    /// Euclidean distance.
    L2,
    /// Negative inner product (for pre-normalised vectors,
    /// maximise dot product ≡ minimise negative dot).
    Dot,
}
