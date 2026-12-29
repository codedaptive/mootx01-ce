import CorpusKit
import CorpusKitTestSupport
import PersistenceKit
import PersistenceKitSQLite
import Testing

@Suite(.serialized, .scratchDirectory)
struct StoreOpenForStorageTests {
    @Test(arguments: [false, true])
    func invertedIndexOpenForStorage(current: Bool) async throws {
        let first = try makeScratchStorage()
        if current {
            let index = try await InvertedIndexStore.openForStorage(storage: first)
            try await index.index(itemID: "document-1", tokens: ["alpha", "beta"])
            await first.close()
        }
        let storage = MigrateRecordingStorage(inner: current
            ? try SQLiteStorage(configuration: first.configuration) : first)
        let index = try await InvertedIndexStore.openForStorage(storage: storage)
        if current {
            #expect(try await index.documentCount() == 1)
            #expect(storage.migratedKitIDs.isEmpty)
            #expect(storage.openedKitIDs == ["InvertedIndexStore"])
        } else {
            #expect(storage.migratedKitIDs == ["InvertedIndexStore"])
        }
        await storage.close()
        let ledger = try SQLiteStorage(configuration: first.configuration)
        #expect(try await ledger.currentSchemaVersion(for: "InvertedIndexStore") == 1)
        await ledger.close()
    }

    @Test(arguments: [false, true])
    func syncStateOpenForStorage(current: Bool) async throws {
        let first = try makeScratchStorage()
        if current {
            _ = try await CorpusSyncEngineStateStore.openForStorage(storage: first)
            _ = try await first.rowStore.upsert(table: "corpus_sync_engine_state", values: [
                "engine_kind": .text("federation"), "initialization_state": .text("initialized")
            ], conflictColumns: ["engine_kind"])
            await first.close()
        }
        let storage = MigrateRecordingStorage(inner: current
            ? try SQLiteStorage(configuration: first.configuration) : first)
        let state = try await CorpusSyncEngineStateStore.openForStorage(storage: storage)
        if current {
            #expect(try await state.state(for: .federation) == .initialized)
            #expect(storage.migratedKitIDs.isEmpty)
            #expect(storage.openedKitIDs == ["CorpusKitSyncEngineState"])
        } else {
            #expect(storage.migratedKitIDs == ["CorpusKitSyncEngineState"])
        }
        await storage.close()
        let ledger = try SQLiteStorage(configuration: first.configuration)
        #expect(try await ledger.currentSchemaVersion(for: "CorpusKitSyncEngineState") == 1)
        await ledger.close()
    }
}
