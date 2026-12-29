import Foundation

/// Wire tag identifying the numeric type of the vector payload.
///
/// Stored as a single byte (raw value 0/1/2/3) in the `vectors.kind`
/// column (INTEGER DEFAULT 0). Do not reorder; the raw values are
/// on-disk and must be stable.
public enum VectorKind: UInt8, Sendable, Equatable, CaseIterable {
    /// 256-bit SimHash / Engram fingerprint. 32 bytes. Metrics:
    /// Hamming and Jaccard. Determinism: bit-identical four-way.
    case binary  = 0
    /// IEEE-754 float32 coefficients. dim×4 bytes. Metrics: cosine,
    /// l2, dot (via SynapseKit's FloatMetric). Determinism:
    /// reproducible-within-config, NOT four-way bit-identical.
    case float32 = 1
    /// Quantized int8 coefficients + per-vector dequant scale. dim
    /// bytes + scale field. Symmetric per-vector quantisation per the
    /// ratified policy (SubstrateKernel `Int8Vec`, SYNAPSEKIT_SPEC §I-4a):
    /// the row carries a non-null `scale` and `dim` bytes; the encoder
    /// span rows written by `VectorStore.writeSpanVectors` are the
    /// producers. Never enters the resident Hamming array or the float
    /// indexes; read from the table by the span, RI-representation and
    /// centroid read paths (`spanVectors`, `nearestSpans`,
    /// `findNearestRIRepresentation`, `centroidContributions`, `getPayload`).
    case int8    = 2
    /// Container centroid/topic coefficients, dim×4 little-endian float bytes.
    /// Read only by the container lane; never joins source float indexes.
    case container = 3
}
