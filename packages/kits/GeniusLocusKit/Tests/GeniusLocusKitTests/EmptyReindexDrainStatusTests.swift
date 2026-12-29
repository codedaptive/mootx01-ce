// EmptyReindexDrainStatusTests.swift
// An empty reindex leaves only the retrain-basis lane draining.

import Testing
import Foundation
import LocusKit
import CorpusKit
import CorpusKitProviders
import CorpusKitWholeRecordDense
@testable import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import IntellectusLib
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Empty reindex drain status", .serialized)
struct EmptyReindexDrainStatusTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    @Test func emptyReindexLeavesOnlyRetrainBasisDraining() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "reindex-empty-contract")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
        _ = try await kit.reindexMissing(handle: handle, now: now)
        let deadline = ContinuousClock.now + .seconds(5)
        var statuses = try await kit.drainStatuses(handle, now: Date())
        while ContinuousClock.now < deadline && statuses.filter({ $0.name != DrainStatus.retrainBasisName }).contains(where: { $0.pending != 0 }) {
            await Task.yield()
            statuses = try await kit.drainStatuses(handle, now: Date())
        }
        let others = statuses.filter { $0.name != DrainStatus.retrainBasisName }
        #expect(!others.isEmpty && others.allSatisfy { $0.pending == 0 })
        let basis = try #require(statuses.first { $0.name == DrainStatus.retrainBasisName })
        #expect(basis.isDraining && basis.pending == 1)
    }

    @Test func providerTrainOwedAloneKeepsRetrainBasisDraining() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let params = EstateProvisionParams(estateName: "Provider train status", kind: .glk, zoomWindowLow: 1,
            zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "provider-train-status"), params: params,
            embeddingModels: [.deterministic], now: now)
        let corpus = try #require(await kit.corpusKits[handle])
        try #require(try await corpus.basisRetrainOwed() == false)
        for pending in [1, 0] {
            let statuses = try await kit.drainStatuses(handle, now: now)
            let basis = try #require(statuses.first { $0.name == DrainStatus.retrainBasisName })
            #expect(basis.pending == pending)
            #expect(basis.detail == "signal: lsa basis with ri")
            #expect(try await corpus.runProviderTrainDuty(now: now) == (pending == 1))
        }
        try await kit.close(handle)
    }
}
