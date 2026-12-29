// MARK: - Float metrics

/// Metrics defined over float32 dense embedding vectors (the float lane).
///
/// SynapseKit owns this type: dense-embedding distance is a SynapseKit
/// concern. The float
/// lane is reproducible-within-config, NOT four-way bit-identical — see the
/// determinism boundary note in DenseMetric.swift.
public enum FloatMetric: Sendable, Equatable, Hashable {
    /// Cosine distance: 1 - (a·b) / (‖a‖·‖b‖).
    case cosine
    /// Euclidean L2 distance: √Σ(aᵢ−bᵢ)².
    case l2
    /// Negative dot product (so smaller = nearer, matching cosine/l2 ordering).
    case dot
}
