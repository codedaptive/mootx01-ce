// SidecarFreshnessTests+Fixtures.swift
//
// The engram and write helpers of SidecarFreshnessTests (SidecarFreshnessTests.swift).

import Testing
import Foundation
import EngramLib
import PersistenceKit
@testable import SynapseKit

extension SidecarFreshnessTests {
    /// Distinct fingerprints: old-i lives in block0, new-i in block3, so the
    /// two generations never collide on distance and the probe (new-0) ranks
    /// the serving rows unambiguously.
    static func oldEngram(_ i: UInt64) -> Engram { Engram(blocks: 0x0101 << i, 0, 0, 0) }

    static func newEngram(_ i: UInt64) -> Engram { Engram(blocks: 0, 0, 0, 0x8080 << i) }

    static func write(_ store: VectorStore, itemID: String, engram: Engram) async throws {
        try await store.addPayload(itemID: itemID, vectorIndex: 0,
                                   payload: VectorPayload(engram: engram),
                                   modelID: modelID, modelVersion: "v1", filedAt: filedAt)
    }
}
