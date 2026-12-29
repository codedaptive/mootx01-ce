import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import SynapseKit
import Testing

import CorpusKit

extension CorpusSyncEngineStateTests {
    // MARK: Durable initialization across a reopen

    /// A reopened estate whose sync engine was initialised earlier, on another
    /// instance, has no normal public enable on the instance in hand. Its expunge refuses closed
    /// and writes nothing. After one normal public enable and disable on that instance, expunge
    /// succeeds and the outbound fence holds the covered keys.
    @Test func initializedDisabledReopenRequiresPublicInitializationOrRefusesClosed() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let first = try await makeDevice("initialized-first")
            try await first.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let manifest = CorpusKitSync.manifest(zoneIdentifier: "initialized")
            let engine = FederationSyncEngine()
            try await CorpusKitSync.enable(engine: engine, kind: .federation, manifest: manifest, storage: first.storage)
            try await engine.disable()

            let second = try await reopen(first)
            let textsBefore = try await chunkSnapshot(second.storage, source: sourceS)
            let refused = await thrownError {
                try await second.corpus.expunge(sourceID: sourceS, now: tExpunge)
            }
            #expect(refused != nil, "an expunge on a reopened, unenabled estate was not refused")
            let textsAfter = try await chunkSnapshot(second.storage, source: sourceS)
            #expect(textsAfter == textsBefore, "the refused expunge changed chunk rows")
            let erasures = try await rowsIfPresent(second.storage, table: CorpusErasureStore.tableName)
            #expect(erasures.isEmpty, "the refused expunge wrote an erasure row")

            let retry = FederationSyncEngine()
            try await CorpusKitSync.enable(engine: retry, kind: .federation, manifest: manifest, storage: second.storage)
            try await retry.disable()
            try await second.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let fence = try await rowsIfPresent(second.storage, table: FederationSyncEngine.outboundFenceTable)
            #expect(!fence.isEmpty, "the outbound fence holds no covered key after the public enable and disable")
        }
    }
}
