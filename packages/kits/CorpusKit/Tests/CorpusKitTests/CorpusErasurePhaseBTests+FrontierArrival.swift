// Past 150 lines: the frontier-arrival steps for CorpusErasurePhaseBTests's tests; one file keeps the helpers its tests share.

import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing

@testable import CorpusKit

extension CorpusErasurePhaseBTests {
    /// A Storage that forwards every call to `base` and runs one armed action at the
    /// start of the next transaction, before `base` begins it. The action writes through
    /// the unwrapped base, so a frontier can arrive between a chunk's stamp and its
    /// canonical transaction with no nested transaction. The decorator is not a
    /// SQLiteStorage, so an import through it takes the serial route.
    final class FrontierArrivalStorage: Storage, @unchecked Sendable {
        // @unchecked: `base` is Sendable by protocol; the armed action and the fire count are guarded by `lock`.
        private let base: any Storage
        private let lock = NSLock()
        private var armed: (@Sendable () async throws -> Void)?
        private var fires = 0

        init(wrapping base: any Storage) {
            self.base = base
        }

        /// The number of armed actions that have run.
        var firedCount: Int {
            lock.lock()
            defer { lock.unlock() }
            return fires
        }

        /// Runs `action` once, at the start of the next transaction.
        func armOnce(_ action: @escaping @Sendable () async throws -> Void) {
            lock.lock()
            defer { lock.unlock() }
            armed = action
        }

        private func takeArmed() -> (@Sendable () async throws -> Void)? {
            lock.lock()
            defer { lock.unlock() }
            guard let action = armed else { return nil }
            armed = nil
            fires += 1
            return action
        }

        var configuration: EstateConfiguration { base.configuration }

        var rowStore: any RowStore { base.rowStore }

        var blobStore: any BlobStore { base.blobStore }
        var auditLog: any AuditLog { base.auditLog }
        var observer: any StorageObserver { base.observer }

        var datasetStore: any DatasetStore {
            get throws { try base.datasetStore }
        }

        var encryptionPending: Bool { base.encryptionPending }

        func open(schema: SchemaDeclaration) async throws {
            try await base.open(schema: schema)
        }

        func openExisting(schema: SchemaDeclaration) async throws {
            try await base.openExisting(schema: schema)
        }

        func tableExists(_ name: String) async throws -> Bool {
            try await base.tableExists(name)
        }

        func close() async { await base.close() }

        func transaction<T: Sendable>(
            isolation: IsolationLevel,
            _ block: @Sendable (any StorageTransaction) async throws -> T
        ) async throws -> T {
            if let action = takeArmed() { try await action() }
            return try await base.transaction(isolation: isolation, block)
        }

        func withBulkWrites<T: Sendable>(
            _ body: @Sendable () async throws -> T
        ) async throws -> T {
            try await base.withBulkWrites(body)
        }

        func withDeferredCheckpoints<T: Sendable>(
            walPages: Int, _ body: @Sendable () async throws -> T
        ) async throws -> T {
            try await base.withDeferredCheckpoints(walPages: walPages, body)
        }

        func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
            try await base.captureInventorySnapshot(limits: limits)
        }

        func currentSchemaVersion() async throws -> Int {
            try await base.currentSchemaVersion()
        }

        func currentSchemaVersion(for kitID: String) async throws -> Int {
            try await base.currentSchemaVersion(for: kitID)
        }

        func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
            try await base.schemaLedgerVersion(for: kitID)
        }

        func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
            try await base.renameSchemaKit(from: oldKitID, to: newKitID)
        }

        func migrate(to schema: SchemaDeclaration) async throws {
            try await base.migrate(to: schema)
        }
    }

    /// One file estate reached through the arrival decorator, holding one real RI
    /// provider and one anchor ingested before the decorator is armed.
    struct ArrivalRig {
        let base: SQLiteStorage
        let arrival: FrontierArrivalStorage
        let corpus: Corpus
    }

    func makeArrivalRig(_ name: String) async throws -> ArrivalRig {
        let url = TestScratch.directory
            .appendingPathComponent("corpus-erasure-phase-b-\(name)-\(UUID().uuidString).sqlite3")
        let base = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        let arrival = FrontierArrivalStorage(wrapping: base)
        let corpus = try await Corpus(storage: arrival, models: [.randomIndexing(provider: RandomIndexingProvider())])
        // One document is enough for a positive keyword score: the BM25 idf,
        // ln(1 + (N - df + 0.5) / (df + 0.5)), is ln(4/3) for N = df = 1.
        try await corpus.ingest(textT, sourceID: sourceT, now: tIngest)
        return ArrivalRig(base: base, arrival: arrival, corpus: corpus)
    }

    /// The target's terms, which the anchor vocabulary must not hold, so a folded
    /// target would show in the persisted RI counts.
    static let arrivalNovelTerms = ["glaciers", "carve", "deep", "valleys"]

    /// A term the seeded anchor holds, so the restored probe is shown to hold real
    /// vocabulary and its membership answers are not a constant false.
    static let arrivalAnchorTerm = "orchard"

    /// A fresh RI probe restored from the persisted counts of the RI key, through the
    /// public route a restart takes: restore into an empty provider, then read it.
    func restoredRIProbe(_ storage: any Storage) async throws -> RandomIndexingProvider {
        let probe = RandomIndexingProvider()
        let restored = try await CorpusProviderCountsStore(storage: storage).restoreCounts(
            into: probe, modelID: probe.modelID, modelVersion: probe.modelVersion)
        try #require(restored, "the persisted RI counts did not restore")
        return probe
    }

    /// A frontier arrives after the chunk is stamped and before its canonical transaction.
    /// The canonical write keeps the allocated row, scrubbed, and excludes that chunk from derived work.
    func expectArrivalScrubs(
        _ rig: ArrivalRig, target: IdentityVectors.Chunk, allocate: () async throws -> Void
    ) async throws {
        let base = rig.base
        let anchorBefore = await rig.corpus.maintainedVocabAnchor()
        try #require(anchorBefore > 0, "precondition: the RI anchor holds no maintained vocabulary")
        let probeBefore = try await restoredRIProbe(base)
        try #require(probeBefore.countsVocabularySize == anchorBefore,
                     "precondition: the persisted RI counts do not match the live anchor")
        try #require(probeBefore.countsContainsTerm(Self.arrivalAnchorTerm),
                     "positive control: the restored RI counts do not hold the seeded anchor term")
        for term in Self.arrivalNovelTerms {
            try #require(!probeBefore.countsContainsTerm(term),
                         "precondition: \(term) is already in the anchor vocabulary")
        }
        let bm25Before = try #require(try await keywordScore(rig.corpus, "orchard", sourceID: sourceT))
        try #require(bm25Before > 0, "precondition: the anchor is keyword-ranked before the arrival")

        rig.arrival.armOnce {
            _ = try await CorpusErasureStore(storage: base).recordErasure(sourceID: sourceS, stamp: Self.localExpungeFrontier)
        }
        try await allocate()

        try #require(rig.arrival.firedCount == 1, "the arrival fired \(rig.arrival.firedCount) times, expected once")
        let rows = try await chunkRows(base, source: sourceS)
        try #require(uuidSet(rows) == [target.expectedUuid],
                     "the canonical row does not keep the id allocated before the frontier arrived")
        let row = try #require(rows.first)
        #expect(isScrubbed(row), "the canonical row kept its text after the frontier arrived")
        #expect(row["content_hash"] == nil || row["content_hash"] == .null, "the scrubbed row kept its content hash")
        let stamp = try #require(storedStamp(row))
        #expect(stamp <= Self.localExpungeFrontier, "the retained stamp is above the arriving frontier")

        try await expectNoDerivedWork(rig.corpus, base: base, id: target.expectedUuid)
        #expect(try await keywordScore(rig.corpus, "orchard", sourceID: sourceT) == bm25Before,
                "the scrubbed chunk changed the anchor's keyword score")
        let anchorAfter = await rig.corpus.maintainedVocabAnchor()
        #expect(anchorAfter == anchorBefore, "the scrubbed chunk moved the live maintained vocabulary anchor")
        let probeAfter = try await restoredRIProbe(base)
        #expect(probeAfter.countsVocabularySize == anchorBefore,
                "the persisted RI counts gained vocabulary from the scrubbed chunk")
        #expect(probeAfter.countsContainsTerm(Self.arrivalAnchorTerm),
                "positive control: the restored RI counts lost the seeded anchor term")
        for term in Self.arrivalNovelTerms {
            #expect(!probeAfter.countsContainsTerm(term), "the scrubbed chunk folded \(term) into the persisted counts")
        }
    }

    /// The scrubbed chunk has no keyword posting, no document length and no vector in any
    /// generation under either spelling of its id, and it is not keyword-ranked for its own tokens.
    func expectNoDerivedWork(_ corpus: Corpus, base: any Storage, id: UUID) async throws {
        for spelling in [id.uuidString, id.uuidString.lowercased()] {
            let postings = try await rowsForItem(base, table: "iix_termfreqs", itemID: spelling)
            #expect(postings.isEmpty, "a keyword posting exists for the scrubbed id \(spelling)")
            let lengths = try await rowsForItem(base, table: "iix_doclens", itemID: spelling)
            #expect(lengths.isEmpty, "a document length exists for the scrubbed id \(spelling)")
            let vectors = try await rowsForItem(base, table: "vectors", itemID: spelling)
            #expect(vectors.isEmpty, "a vector exists for the scrubbed id \(spelling)")
        }
        let sources = try await keywordSources(corpus, "glaciers")
        #expect(!sources.contains(sourceS), "the scrubbed chunk is keyword-ranked for its own tokens")
    }
}
