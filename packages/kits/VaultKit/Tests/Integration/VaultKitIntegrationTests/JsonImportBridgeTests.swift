import Testing
import Foundation
import CorpusKit
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// JsonImportBridge tests that need a provisioned estate: GeniusLocusKit mounts
// a Corpus and its encode queue, so an import's deferred encode enqueue has
// somewhere to land. Integration by path (S-456).

// The deferred encode enqueue (phase 7).
@Suite("JsonImportBridge enqueue + receipt")
struct JsonImportReceiptTests {

    /// The seed-file fixture the unit suites read, resolved from this source
    /// file's path (Tests/Integration/VaultKitIntegrationTests up to Tests/).
    private static var fixtureSeedURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("VaultKitTests/Fixtures/seedfile/valid_seed.json")
    }

    /// Provisioned estate (Corpus mounted, deterministic embedding model)
    /// so `reindexMissing` can enqueue — same helper shape as
    /// `VaultBridgeTests.openProvisionedEstate`.
    private func openProvisionedEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "jsonimport-encode-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        let token: NewEstateDatabase? = if case let .new(new) = state { new } else { nil }
        let newDatabase = try #require(token, "a fresh InMemory storage classifies as new, got \(state)")
        let params = EstateProvisionParams(
            estateName: "JsonImport Encode Test Estate",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle = try await kit.provision(newDatabase: newDatabase,
            storage: storage, owner: owner, params: params,
            embeddingModels: [.deterministic],
            now: Date(timeIntervalSince1970: 1_767_225_600)
        )
        return (kit, handle)
    }

    @Test("import into a provisioned estate enqueues every record for encode")
    func enqueueReachesRecordCount() async throws {
        let (kit, handle) = try await openProvisionedEstate()
        let bridge = JsonImportBridge(kit: kit)
        // The import instant, after the estate's provision instant.
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        let report = try await bridge.importSeed(
            at: Self.fixtureSeedURL, into: handle, now: now)

        // Every imported record is enqueued; reindexMissing's internal
        // drain polling means the encode work has settled by return, so
        // the enqueued count IS the encoded-drawer count for this seed.
        #expect(report.enqueuedForEncode == 3,
                "all 3 records must be enqueued for encode; got \(report.enqueuedForEncode)")
    }
}

// Each import call queues encode jobs for its OWN drawers only.
//
// The sweep is scoped to the IDs the call wrote or found already present. An
// estate-wide sweep would re-enqueue every unindexed drawer of every other call,
// piling up duplicate jobs. A drawer another call owns is neither counted nor
// queued, and a present, already indexed drawer queues nothing.
@Suite("JsonImportBridge scoped encode enqueue")
struct JsonImportScopedEncodeTests {

    private func seedFile(tag: String, count: Int) throws -> URL {
        let records = (0..<count).map { i in
            """
            {"id":"\(tag)-\(i)","content":"\(tag) record \(i) about quince marmalade",\
            "event_time":"2026-01-0\(i + 1)T09:00:00Z","room":"scoped-encode"}
            """
        }.joined(separator: ",")
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("json-import-scoped-\(tag)-\(UUID().uuidString).json")
        try Data(#"{"format_version":1,"name":"\#(tag)","records":[\#(records)]}"#.utf8).write(to: url)
        return url
    }

    @Test("two imports into one estate enqueue exactly their own drawers")
    func eachCallQueuesItsOwnDrawersOnly() async throws {
        // The test's one instant for the foreign capture, every import and the
        // drain status read; after the provision instant.
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        let token: NewEstateDatabase? = if case let .new(new) = state { new } else { nil }
        let newDatabase = try #require(token, "a fresh InMemory storage classifies as new, got \(state)")
        let handle = try await kit.provision(newDatabase: newDatabase,
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "jsonimport-scoped-encode-tests"),
            params: EstateProvisionParams(
                estateName: "JsonImport Scoped Encode Estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: Date(timeIntervalSince1970: 1_767_225_600))
        let bridge = JsonImportBridge(kit: kit)

        // Two drawers another writer filed row-only: unindexed and unqueued. An
        // estate-wide sweep would count and queue them in every import below.
        _ = try await kit.captureBatch(handle, ["foreign drawer one", "foreign drawer two"].map {
            CaptureFrame(
                content: $0, channel: .typed, room: "foreign",
                latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "foreign-writer",
                embeddingModelID: "test-model-v1")
        }, now: now)
        let foreignOwed = try await kit.encodeUnqueuedOwed(handle)
        #expect(foreignOwed >= 2)

        let seedA = try seedFile(tag: "alpha", count: 2)
        defer { try? FileManager.default.removeItem(at: seedA) }
        let seedB = try seedFile(tag: "beta", count: 3)
        defer { try? FileManager.default.removeItem(at: seedB) }

        let first = try await bridge.importSeed(at: seedA, into: handle, now: now)
        #expect(first.drawersWritten == 2)
        #expect(first.enqueuedForEncode == 2, "call one queues its two drawers only")

        let second = try await bridge.importSeed(at: seedB, into: handle, now: now)
        #expect(second.drawersWritten == 3)
        #expect(second.enqueuedForEncode == 3,
            "call two queues its three drawers only, not call one's or the foreign ones")

        // The foreign drawers were never queued by either call: still owed, and
        // the drain status says so instead of reading idle.
        // Each call's backfill runs on a detached task: wait until the owed
        // count falls back to what the foreign writer (and the estate's own
        // seeded drawers) left, i.e. both calls' five drawers are indexed.
        // The 60-second deadline bounds that wall-clock wait; no estate data
        // is written or read at it.
        let deadline = Date().addingTimeInterval(60)
        while Date() < deadline, try await kit.encodeUnqueuedOwed(handle) > foreignOwed {
            try await Task.sleep(for: .milliseconds(100))
        }
        try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(60))
        let stillOwed = try await kit.encodeUnqueuedOwed(handle)
        #expect(stillOwed == foreignOwed)
        let statuses = try await kit.drainStatuses(handle, now: now)
        let encode = try #require(statuses.first { $0.name == DrainStatus.corpusEncodeName })
        #expect(encode.pending >= 2, "the lane reads the unqueued drawers as pending")

        // A resumed import: its drawers are present and already indexed.
        let resumed = try await bridge.importSeed(at: seedB, into: handle, now: now)
        #expect(resumed.drawersAlreadyPresent == 3)
        #expect(resumed.drawersWritten == 0)
        #expect(resumed.enqueuedForEncode == 0, "present and indexed drawers queue nothing")
    }
}
