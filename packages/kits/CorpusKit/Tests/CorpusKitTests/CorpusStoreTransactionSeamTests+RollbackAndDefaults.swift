// Past 150 lines: the seam's three whole-seam cases (caller rollback, public-default transaction ownership, empty inputs), each covering the seam as a whole rather than one helper.

import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SubstrateTypes
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension CorpusStoreTransactionSeamTests {
    /// A caller transaction that fails after every helper ran rolls back all local state: the
    /// token, the coverage rows, the index states and the generation counter return to their
    /// committed values.
    @Test func caller_rollback_restores_all_local_state() async throws {
        let storage = try await ContentEngineAccountingFoundationTests.migratedStorage(
            CorpusProviderConfigurationStore.schemaDeclaration,
            CorpusProviderCoverageStore.schemaDeclaration,
            CorpusIndexStateStore.schemaDeclaration)
        let config = CorpusProviderConfigurationStore(storage: storage)
        let coverage = CorpusProviderCoverageStore(storage: storage)
        let index = CorpusIndexStateStore(storage: storage)
        try await config.markCurrent("gen-0", now: ContentEngineAccountingFoundationTests.fixedNow)
        try await coverage.markCovered(
            [(contentID: "c1", modelID: "corpus-lsa-v1", basisDigest: "d1")], now: ContentEngineAccountingFoundationTests.fixedNow)
        try await commitStates([
            seamState("a", bitmap: indexBitLexicallyIndexed),
            seamState("r", bitmap: indexBitRemoved | indexBitSharedRowsRetained),
        ], to: storage)
        for _ in 0..<3 {
            _ = try await index.incrementBasisGeneration()
        }
        storage.outerHandleRefuses = true
        var thrown: Error?
        do {
            try await storage.transaction(isolation: .serializable) { txn -> Void in
                try await config.markCurrent("gen-1", now: ContentEngineAccountingFoundationTests.fixedNow, into: txn.rowStore)
                try await coverage.clear(contentID: "c1", into: txn.rowStore)
                try await coverage.markCovered(
                    [(contentID: "c9", modelID: "corpus-lsa-v1", basisDigest: "d9")],
                    now: ContentEngineAccountingFoundationTests.fixedNow, into: txn.rowStore)
                try await index.softRemove(
                    contentID: "a", now: ContentEngineAccountingFoundationTests.fixedNow, sharedRowsRetained: false, into: txn.rowStore)
                try await index.clearSharedRowsRetained(contentIDs: ["r"], into: txn.rowStore)
                _ = try await index.incrementBasisGeneration(into: txn.rowStore)
                try await index.resetGenerationSweep(into: txn.rowStore)

                let token = try await config.generationToken(from: txn.rowStore)
                #expect(token == "gen-1")
                let c9 = try await coverage.coverage(for: "c9", from: txn.rowStore)
                #expect(c9 == ["corpus-lsa-v1": "d9"])
                let generation = try await index.basisGeneration(from: txn.rowStore)
                #expect(generation == 0)
                throw SeamRollbackFault()
            }
        } catch {
            thrown = error
        }
        #expect((thrown as? SeamRollbackFault) != nil)
        storage.outerHandleRefuses = false

        let token = try await config.generationToken()
        #expect(token == "gen-0")
        let c1 = try await coverage.coverage(for: "c1")
        #expect(c1 == ["corpus-lsa-v1": "d1"])
        let c9 = try await coverage.coverage(for: "c9")
        #expect(c9.isEmpty)
        let a = try await index.state(for: "a")
        #expect(a?.operationalBitmap == indexBitLexicallyIndexed)
        let r = try await index.state(for: "r")
        #expect(r?.operationalBitmap == indexBitRemoved | indexBitSharedRowsRetained)
        let generation = try await index.basisGeneration()
        #expect(generation == 3)
    }

    /// The public wrappers keep their own transaction behaviour. The retained clear opens one
    /// serializable transaction for a non-empty input and none for an empty one. Every other
    /// public read and write, on all three stores, opens none. The public generation sweep is not atomic: its counter
    /// reset survives a later read fault.
    @Test func public_defaults_keep_transaction_ownership() async throws {
        let storage = try await ContentEngineAccountingFoundationTests.migratedStorage(
            CorpusProviderConfigurationStore.schemaDeclaration,
            CorpusProviderCoverageStore.schemaDeclaration,
            CorpusIndexStateStore.schemaDeclaration)
        let config = CorpusProviderConfigurationStore(storage: storage)
        let coverage = CorpusProviderCoverageStore(storage: storage)
        let index = CorpusIndexStateStore(storage: storage)
        try await commitStates([
            seamState("r", bitmap: indexBitRemoved | indexBitSharedRowsRetained),
            seamState("a", bitmap: indexBitLexicallyIndexed),
        ], to: storage)

        storage.events.clear()
        try await config.markCurrent("gen-1", now: ContentEngineAccountingFoundationTests.fixedNow)
        _ = try await config.generationToken()
        try await config.invalidate()
        try await coverage.markCovered(
            [(contentID: "c1", modelID: "corpus-lsa-v1", basisDigest: "d1")], now: ContentEngineAccountingFoundationTests.fixedNow)
        _ = try await coverage.coveredContentIDs(modelID: "corpus-lsa-v1", basisDigest: "d1")
        _ = try await coverage.coveredCount(modelID: "corpus-lsa-v1", basisDigest: "d1")
        _ = try await coverage.coverage(for: "c1")
        try await coverage.clear(contentID: "c1")
        try await coverage.clearAll()
        #expect(!storage.events.all.contains("transaction"))

        storage.events.clear()
        try await index.clearSharedRowsRetained(contentIDs: [])
        #expect(storage.events.all.isEmpty)

        try await index.clearSharedRowsRetained(contentIDs: ["r"])
        let retainedTransactions = storage.events.all.filter { $0 == "transaction" }
        #expect(retainedTransactions.count == 1)

        storage.events.clear()
        _ = try await index.activeIndexedCount()
        _ = try await index.removedContentIDs(among: ["r"])
        _ = try await index.states(for: ["a", "r"])
        _ = try await index.allStates()
        _ = try await index.sharedRowsRetainedContentIDs()
        _ = try await index.basisGeneration()
        try await index.softRemove(contentID: "a", now: ContentEngineAccountingFoundationTests.fixedNow, sharedRowsRetained: false)
        #expect(!storage.events.all.contains("transaction"))

        storage.events.clear()
        _ = try await index.incrementBasisGeneration()
        try await index.resetGenerationSweep()
        #expect(!storage.events.all.contains("transaction"))

        _ = try await index.incrementBasisGeneration()
        storage.failReadTable = "corpus_index_state"
        var sweepFault: Error?
        do {
            try await index.resetGenerationSweep()
        } catch {
            sweepFault = error
        }
        storage.failReadTable = nil
        #expect((sweepFault as? ContentEngineAccountingFoundationTests.TapFault) == .readFailed(table: "corpus_index_state"))
        let counter = try await index.basisGeneration()
        #expect(counter == 0)
    }

    /// Empty inputs do no work: no statement is counted, no row is read or written, and no
    /// transaction opens.
    @Test func empty_inputs_do_no_work() async throws {
        let storage = try await ContentEngineAccountingFoundationTests.migratedStorage(CorpusIndexStateStore.schemaDeclaration)
        let store = CorpusIndexStateStore(storage: storage)
        try await commitStates([seamState("r", bitmap: indexBitRemoved | indexBitSharedRowsRetained)], to: storage)
        storage.outerHandleRefuses = true
        try await storage.transaction(isolation: .serializable) { txn -> Void in
            storage.events.clear()
            let before = await store.stateReadStatementCount
            let states = try await store.states(for: [], from: txn.rowStore)
            let after = await store.stateReadStatementCount
            #expect(states.isEmpty)
            #expect(after == before)
            let removed = try await store.removedContentIDs(among: [], from: txn.rowStore)
            let active = try await store.activeIndexedContentIDs(among: [], from: txn.rowStore)
            #expect(removed.isEmpty)
            #expect(active.isEmpty)
            try await store.clearSharedRowsRetained(contentIDs: [], into: txn.rowStore)
            #expect(storage.events.all.isEmpty)
        }
        storage.outerHandleRefuses = false
        let publicStates = try await store.states(for: [])
        #expect(publicStates.isEmpty)
        let publicRetained = try await store.sharedRowsRetainedContentIDs()
        #expect(publicRetained == ["r"])
    }
}
