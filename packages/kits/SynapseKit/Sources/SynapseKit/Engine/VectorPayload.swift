// VectorPayload.swift
//
// The typed vector payload: the atomic unit of vector data in the engine.
//
// Every index (MIH, float, ColBERT, fusion) reaches the engine through this
// type and VectorRecordKey, never through another index. New fields are added
// here through a spec update, not locally.
//
// Binary payloads (kind == .binary) are EXACTLY the existing Engram
// wire form — 32 bytes, 4×UInt64 little-endian — so VectorPayload and
// Engram are inter-convertible with zero copy of meaning and every
// existing binary conformance vector still holds.
//
// Float32 payloads: dim×4 bytes, IEEE-754 little-endian, no scale.
// Int8 payloads: dim bytes (two's-complement quantised coefficients) plus
// the per-vector dequantisation `scale`. The quantisation policy is the
// symmetric per-vector policy (SubstrateKernel `Int8Vec`: scale = max|v|/127, q = round-half-away
// (v/scale) clamped to ±127, similarity = Σ u·q × scale). Int8 rows are
// written by `VectorStore.writeSpanVectors` (one row per encoder span,
// `vector_index` = span index) and read back by `spanVectors`. The quantisation
// policy is SYNAPSEKIT_SPEC §I-4a; the span-row layout is §I-4b.

import EngramLib
import Foundation

/// The typed vector payload: kind tag + dimensionality + raw bytes +
/// optional int8 dequantization scale.
///
/// This is the lowest-level envelope the engine passes around. It
/// carries no index metadata (that lives in VectorRecordKey).
///
/// Thread-safety: value type, fully Sendable.
public struct VectorPayload: Sendable, Equatable {

    // MARK: - Stored fields

    /// Numeric type of the stored vector.
    public let kind: VectorKind

    /// Number of logical dimensions.
    /// - `.binary`: always 256 (the Engram is 256-bit).
    /// - `.float32`: variable; bytes.count == dim × 4.
    /// - `.int8`: variable; bytes.count == dim.
    public let dim: UInt32

    /// Raw vector bytes in the canonical wire format.
    /// - `.binary`: 32 bytes — exactly the Engram wire form (4×UInt64 LE).
    /// - `.float32`: dim×4 bytes, IEEE-754 single-precision, little-endian.
    /// - `.int8`: dim bytes, quantized signed integers.
    public let bytes: [UInt8]

    /// Dequantization scale for int8 vectors; nil for binary and float32.
    /// Multiply each int8 coefficient by this value to recover the
    /// approximate float32 (`Int8Vec.dequantize`); a float query scores a
    /// stored int8 vector as `Σ u_i × q_i × scale` (`Int8Vec.dotQuery`).
    /// Non-nil on every persisted int8 row: `decodePayload` treats an int8
    /// row without a scale as malformed. See SYNAPSEKIT_SPEC §I-4a.
    public let scale: Float?

    // MARK: - Initialisers

    /// General initialiser. The caller is responsible for consistency
    /// between kind, dim, bytes, and scale.
    public init(kind: VectorKind, dim: UInt32, bytes: [UInt8], scale: Float? = nil) {
        self.kind = kind
        self.dim = dim
        self.bytes = bytes
        self.scale = scale
    }
}
