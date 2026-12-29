// SynapseKitIntegrationTestSupport+ShadowHelpers.swift
//
// Shadow mutation transaction: the RNG, the engram and input helpers, and the error, wait and settle
// helpers.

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

/// SplitMix64 PRNG, the algorithm the unit suites' copies use.
struct SplitMix64: Sendable {
    var state: UInt64

    mutating func next() -> UInt64 {
        state &+= 0x9e37_79b9_7f4a_7c15
        var z = state
        z = (z ^ (z >> 30)) &* 0xbf58_476d_1ce4_e5b9
        z = (z ^ (z >> 27)) &* 0x94d0_49bb_1331_11eb
        return z ^ (z >> 31)
    }
}

func engramFor(_ seed: UInt64) -> Engram {
    var rng = SplitMix64(state: seed)
    return Engram(blocks: rng.next(), rng.next(), rng.next(), rng.next())
}

func binaryInput(_ item: String, _ model: String, seed: UInt64) -> VectorPayloadInput {
    VectorPayloadInput(itemID: item, vectorIndex: 0, payload: VectorPayload(engram: engramFor(seed)),
                       modelID: model, modelVersion: "1", filedAt: Fixture.now)
}

func caught<R>(_ operation: () async throws -> R) async -> (any Error)? {
    do {
        _ = try await operation()
        return nil
    } catch {
        return error
    }
}

/// Deadline-bounded poll: returns as soon as `condition` holds, yielding between checks.
/// Thirty seconds bounds failure within the suite's one-minute time limit.
func waitUntil(_ condition: () async -> Bool) async -> Bool {
    let clock = ContinuousClock()
    let deadline = clock.now.advanced(by: .seconds(30))
    while clock.now < deadline {
        if await condition() { return true }
        await Task.yield()
    }
    return false
}

/// True once the store holds no queued notification and no scheduled worker.
func settle(_ store: VectorStore) async -> Bool {
    await waitUntil {
        let work = await store._residentNotificationWorkForTesting()
        return work.queued == 0 && !work.scheduled
    }
}
