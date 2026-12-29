// SynapseKitTestSupport+IndexHNSWCoherence.swift
//
// Fixtures shared by the HNSW coherence suites: HCACacheCoherenceTests,
// HCBEntryPointRepairTests, HCCRowValidationTests and HCDDiscriminatingTests
// (one file each).
//
// Tests for HNSW graph coherence in SynapseKit's HNSW layer.
//
// Cache eviction: deleting a vector evicts the in-memory HNSW graph alongside
//   the float lane, so a stale graph cannot serve the deleted item's bytes.
//
// Entry-point repair: tombstoning a node (directly, or by upserting an existing
//   itemID) calls repairEntryPoint(), so search never starts from a dead seed.
//
// Persisted-row validation: loadFromGraphRows checks every row before any
//   allocation is sized from `layer` or `neighboursBlob.count`, and rejects the
//   whole graph if any row is out of bounds.
//
// Compact indices: a node whose float vector is gone gets a placeholder tombstone,
//   so later compact indices and neighbour edges stay aligned. vectorStride comes
//   from the first non-tombstoned node, because a placeholder has zero bytes and a
//   zero stride makes search throw invalidPayload.
//
// Generation fixtures: GraphRow literals and loadFromGraphRows calls in these suites use
//   generation 0 and expectedGeneration 0. These engine-level fixtures test graph
//   topology and loading, not generation filtering, so 0 is correct for all of them.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// Test-local mirror of the production constant `hnswMaxPersistedLayer`
// (Sources/SynapseKit/Engine/hnswMaxPersistedLayer.swift), used as the layer cap in
// HCCRowValidationTests and HCDDiscriminatingTests+CorruptRow.
//
// Drift is caught, not silent: if production ever raises the cap above 32, a
// layer of 33 becomes valid, the graph loads, and the huge-layer test's `!hasGraph`
// expectation fails loudly on the next run.
let testHnswMaxPersistedLayer: Int = 32

// MARK: - SplitMix64HC (local copy — no cross-suite collision)

/// SplitMix64 RNG for reproducible vector generation.
/// Named SplitMix64HC to avoid symbol collision with other test suite copies.
struct SplitMix64HC {
    var state: UInt64

    mutating func next() -> UInt64 {
        state &+= 0x9e3779b97f4a7c15
        var z = state
        z = (z ^ (z >> 30)) &* 0xbf58476d1ce4e5b9
        z = (z ^ (z >> 27)) &* 0x94d049bb133111eb
        return z ^ (z >> 31)
    }

    /// Uniform Float in [-1, 1].
    mutating func nextFloat() -> Float {
        let bits = UInt32(truncatingIfNeeded: next() >> 33)
        let f = Float(bits) / Float(UInt32.max)
        return f * 2.0 - 1.0
    }
}
