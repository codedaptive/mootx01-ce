// SynapseKitIntegrationTestSupport+BatchFloatGuards.swift
//
// Batch float resident guards: the fixtures shared by the five batch float guard suites
// (BatchFloatResidentMirrorTests, BatchFloatResidentInstallGuardTests,
// BatchFloatResidentCoherenceTests, BatchFloatResidentSwapTests and BatchFloatResidentReconcileTests;
// each suite's own fixtures are in its `+Fixtures.swift`). They are copied from the unit suites those
// tests came from (WriteMirrorOrderTests, HNSWInstallGuardTests, FloatLaneCoherenceTests,
// ShadowSwapTests, HNSWPersistenceTests), which still use them. Same seeds, corpus shapes and
// thresholds, so each test sees the rows it saw in its unit suite.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
@testable import SynapseKit


extension SplitMix64 {
    /// Uniform Float in [-1, 1]: the write mirror, install guard and
    /// persistence suites' draw.
    mutating func nextSignedFloat() -> Float {
        let bits = UInt32(truncatingIfNeeded: next() >> 33)
        return Float(bits) / Float(UInt32.max) * 2.0 - 1.0
    }

    /// Uniform Float in [0, 1) from the high 23 bits: the shadow swap suite's draw.
    mutating func nextUnitFloat() -> Float {
        Float(next() >> 41) / Float(1 << 23)
    }
}

/// `v` scaled to unit length; a zero vector is returned as it is.
func unitNormalized(_ v: [Float]) -> [Float] {
    let norm = v.reduce(Float(0)) { $0 + $1 * $1 }.squareRoot()
    guard norm > 0 else { return v }
    return v.map { $0 / norm }
}

/// A unit vector of `dim` signed draws.
func signedUnitVector(dim: Int, rng: inout SplitMix64) -> [Float] {
    unitNormalized((0..<dim).map { _ in rng.nextSignedFloat() })
}

/// The write a write-mirror interleave starts from inside the first write's
/// mirror; records when it has finished.
actor SecondWrite {
    private(set) var isDone = false

    func finish() { isDone = true }
}
