// DenseIndex.swift
//
// The engine seam: one protocol, three implementations (BruteForceIndex,
// MIHIndex, FloatBruteForceIndex).
//
// Consumers depend on this seam, not on any one implementation: a holder of
// a `DenseIndex` does not need to know which index is behind it.
//
// Two kinds of index:
//   .bruteForce  — kernel scan over ResidentVectorArray.
//                  Always available. Binary-lane conformance oracle.
//                  The exact float-lane path is FloatBruteForceIndex.
//   .mih         — Multi-Index Hashing, exact Hamming KNN,
//                  sub-linear (binary lane only).
//
// The protocol is intentionally thin: build + search + add + remove.
// Index-specific configuration (MIH band count m, ANN params) lives on
// the concrete conforming types, not on this protocol.
//
// Swift 6 strict concurrency: the protocol is Sendable. Conforming
// actors supply their own isolation boundary; conforming structs/
// classes must be explicitly Sendable.

import Foundation

// MARK: - DenseIndex protocol

/// The engine seam: pluggable dense index over a ResidentVectorArray.
///
/// BruteForceIndex and MIHIndex conform to this
/// protocol. Callers that hold a `DenseIndex` reference are
/// lane-agnostic.
///
/// Conforming types are free to be actors or structs; the protocol
/// itself is `Sendable`-constrained so it can cross actor boundaries.
///
/// Correctness contract (arch spec §3.1):
///   - BruteForceIndex is the oracle. MIH results are gated against
///     BruteForce in conformance tests.
///   - Distance on the binary lane is computed ONLY by SubstrateKernel.
public protocol DenseIndex: Sendable {

    /// The kind of implementation backing this index.
    var kind: IndexKind { get }

    /// (Re-)build the index from a resident array.
    ///
    /// Implementations must be able to call `build` multiple times;
    /// the second call replaces the current index state. This is the
    /// warm-start path when the database is reopened.
    ///
    /// Complexity: O(n) for brute-force (index = array); O(n·m) for MIH.
    func build(from array: ResidentVectorArray) async

    /// k-nearest neighbours by DenseMetric, optionally filtered.
    ///
    /// Returns up to k DenseHit values nearest first, with ties broken by
    /// vecHash ascending and then the full key ascending per the universal
    /// tie-break rule (SPEC B-6).
    ///
    /// - Parameters:
    ///   - probe: the query vector. Must have the same kind and dim
    ///     as the vectors in this index, or the call throws
    ///     SynapseKitError.invalidPayload.
    ///   - metric: the distance metric. Must be compatible with the
    ///     probe's kind (binary metric for binary payloads, float
    ///     metric for float payloads).
    ///   - k: maximum number of results. May return fewer if the
    ///     index contains fewer live records after filtering.
    ///   - filter: optional metadata pre-filter. Nil means no filter.
    func search(
        probe: VectorPayload,
        metric: DenseMetric,
        k: Int,
        filter: MetadataFilter?
    ) async throws -> [DenseHit]

    /// Add one vector record to the index.
    ///
    /// Additive-only: if a record with the same key already exists,
    /// the behaviour is implementation-defined (brute-force overwrites;
    /// MIH may require remove + insert). The ResidentArrayStore is responsible for ensuring uniqueness before calling add.
    func add(key: VectorRecordKey, vector: VectorPayload) async throws

    /// Remove the record identified by key from the index.
    ///
    /// No-op if the key is not present. After removal the slot is
    /// tombstoned; it is excluded from future searches until compaction.
    func remove(key: VectorRecordKey) async throws
}
