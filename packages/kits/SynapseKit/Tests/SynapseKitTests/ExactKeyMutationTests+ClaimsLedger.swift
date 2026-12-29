// ExactKeyMutationTests+ClaimsLedger.swift
//
// ExactKeyMutationTests: the representation claims ledger. The suite: ExactKeyMutationTests.swift; its
// helpers: ExactKeyMutationTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension ExactKeyMutationTests {
    // MARK: - Representation claims ledger

    @Test func claimsLedgerTracksSharedAndExclusiveOwnership() async throws {
        let storage = try makeScratchStorage()
        try await storage.migrate(to: VectorRepresentationClaims.schemaDeclaration)
        let claims = VectorRepresentationClaims(storage: storage)
        let key = VectorRepresentationKey(
            modelID: "minilm-v6", modelVersion: "1.0.0", vectorIndex: 1)

        // Unclaimed at first — never treated as exclusive.
        #expect(try await claims.isUnclaimed(key: key))
        #expect(try await !claims.isExclusive(consumer: "corpus", key: key))

        // One claimant → exclusive.
        try await claims.registerClaim(consumer: "corpus", key: key, now: now)
        #expect(try await claims.isExclusive(consumer: "corpus", key: key))
        #expect(try await claims.claimants(key: key) == ["corpus"])

        // Two claimants → shared: NEITHER is exclusive, so neither may
        // delete the representation's rows.
        try await claims.registerClaim(consumer: "glk-encode", key: key, now: now)
        #expect(try await !claims.isExclusive(consumer: "corpus", key: key))
        #expect(try await !claims.isExclusive(consumer: "glk-encode", key: key))
        #expect(try await claims.claimants(key: key) == ["corpus", "glk-encode"])

        // Releasing one claim restores the other's exclusivity.
        try await claims.releaseClaim(consumer: "corpus", key: key)
        #expect(try await claims.isExclusive(consumer: "glk-encode", key: key))

        // Releasing the last claim leaves the key unclaimed.
        try await claims.releaseClaim(consumer: "glk-encode", key: key)
        #expect(try await claims.isUnclaimed(key: key))
    }

    @Test(arguments: [Int64(-1), Int64(UInt32.max) + 1])
    func claimsSkipOutOfRangeVectorIndices(invalidIndex: Int64) async throws {
        let storage = try makeScratchStorage()
        try await storage.migrate(to: VectorRepresentationClaims.schemaDeclaration)
        for index in [invalidIndex, 7] {
            _ = try await storage.rowStore.insert(table: "vector_rep_claims", values: [
                "model_id": .text("model"),
                "model_version": .text("v1"),
                "vector_index": .int(index),
                "consumer": .text("corpus"),
                "claimed_at": .timestamp(now)
            ])
        }
        let claims = VectorRepresentationClaims(storage: storage)
        let valid = VectorRepresentationKey(modelID: "model", modelVersion: "v1", vectorIndex: 7)
        #expect(try await claims.claims(consumer: "corpus") == [valid])
    }

    @Test func claimsLedgerEnumeratesAndBulkReleasesPerConsumer() async throws {
        let storage = try makeScratchStorage()
        try await storage.migrate(to: VectorRepresentationClaims.schemaDeclaration)
        let claims = VectorRepresentationClaims(storage: storage)
        let binary = VectorRepresentationKey(
            modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 0)
        let float = VectorRepresentationKey(
            modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 1)
        let shared = VectorRepresentationKey(
            modelID: "minilm-v6", modelVersion: "1.0.0", vectorIndex: 1)

        try await claims.registerClaim(consumer: "corpus", key: binary, now: now)
        try await claims.registerClaim(consumer: "corpus", key: float, now: now)
        try await claims.registerClaim(consumer: "corpus", key: shared, now: now)
        try await claims.registerClaim(consumer: "glk-encode", key: shared, now: now)

        #expect(try await claims.claims(consumer: "corpus") == [binary, float, shared].sorted())

        // Index teardown: the corpus releases everything it claims; the
        // shared key stays claimed by the retained lane.
        try await claims.releaseAllClaims(consumer: "corpus")
        #expect(try await claims.claims(consumer: "corpus").isEmpty)
        #expect(try await claims.claimants(key: shared) == ["glk-encode"])
        #expect(try await claims.isUnclaimed(key: binary))
    }
}
