// SynapseKitTestSupport+ParticipantActions.swift
//
// Shadow mutation transaction: what each participant arranges, performs and leaves.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowMutationParticipant {
    /// Durable state the participant acts on, made through ordinary calls.
    func arrange(_ store: VectorStore, _ claims: VectorRepresentationClaims) async throws {
        switch self {
        case .begin, .payloads, .claimRegister:
            try await addOrdinary(store, "served", seed: 500)
        case .publishRegistry, .clearOwned, .abandon:
            try await addOrdinary(store, "served", seed: 500)
            _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model])
            try await addOrdinary(store, "shadow-row", seed: 501)
        case .claimRelease:
            try await claims.registerClaim(consumer: "corpus", key: Fixture.key, now: Fixture.now)
        }
    }

    func perform(_ store: VectorStore, _ claims: VectorRepresentationClaims, _ rows: any RowStore) async throws {
        switch self {
        case .begin: _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
        case .publishRegistry: try await store.publishShadowRegistry(modelIDs: [Fixture.model], into: rows)
        case .clearOwned:
            _ = try await store.clearOwnedShadowGeneration(modelID: Fixture.model, expectedGeneration: 1, into: rows)
        case .abandon: _ = try await store.abandonShadowGeneration(modelIDs: [Fixture.model], into: rows)
        case .payloads: try await store.addPayloads([floatInput("session-item", seed: 502)], into: rows)
        case .claimRegister:
            try await claims.registerClaim(consumer: "corpus", key: Fixture.key, now: Fixture.now, into: rows)
        case .claimRelease: try await claims.releaseClaim(consumer: "corpus", key: Fixture.key, into: rows)
        }
    }

    /// Whether the participant's durable transition is present.
    func transitioned(_ tap: TapStorage, _ claims: VectorRepresentationClaims) async throws -> Bool {
        switch self {
        case .begin: return try await registry(tap) == RegistryRow(serving: 0, shadow: 1, state: "building")
        case .publishRegistry:
            return try await registry(tap) == RegistryRow(serving: 1, shadow: nil, state: "pending-reclaim")
        case .clearOwned: return try await vectorCount(tap, generation: 1) == 0
        case .abandon: return try await registry(tap)?.state == "abandoned"
        case .payloads: return !(try await generations(tap, item: "session-item").isEmpty)
        case .claimRegister: return try await claims.claimants(key: Fixture.key) == ["corpus"]
        case .claimRelease: return try await claims.claimants(key: Fixture.key).isEmpty
        }
    }
}
