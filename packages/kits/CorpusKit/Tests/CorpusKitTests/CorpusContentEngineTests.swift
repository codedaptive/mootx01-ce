import CorpusKitTestSupport
import CorpusKitProviders
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SynapseKit
import Testing

@testable import CorpusKit

@Suite(.serialized, .scratchDirectory)
struct CorpusContentEngineTests {
    /// The caller-supplied instant shared with the Rust content-engine fixtures.
    let now = Date(timeIntervalSince1970: 1_700_000_000)

    @Test func derivedKeysAreCanonicalContentIDs() async throws {
        let (engine, store, storage) = try await makeStandalone()
        try await store.put("The moon landing was in 1969.", id: "drawer-moon", now: now)
        try await store.put("Rust ownership isolates state.", id: "drawer-rust", now: now)
        try await engine.indexContent(id: "drawer-moon", now: now)
        try await engine.indexContent(id: "drawer-rust", now: now)

        #expect(try await itemIDs(storage, table: "vectors", column: "item_id")
            == ["drawer-moon", "drawer-rust"])
        // Absence from the catalog, not a thrown row read (an undeclared
        // table refuses the read whether or not it exists).
        #expect(try await storage.tableExists("chunks") == false)

        let hits = try await engine.recall("moon landing", limit: 10, now: now)
        let first = try #require(hits.first)
        #expect(first.id == "drawer-moon")
        #expect(first.evidence == nil)
        let keyword = try await engine.bm25TopK(query: "ownership isolates", limit: 5)
        #expect(keyword.first?.id == "drawer-rust")
        #expect(try await engine.indexedContentIDs() == ["drawer-moon", "drawer-rust"])
    }

    @Test func staleJobIsRejectedWithoutCheckpointAdvance() async throws {
        let (engine, store, storage) = try await makeStandalone()
        let rev1 = try await store.put("First revision.", id: "drawer-1", now: now)
        let change = CorpusContentChange.upsert(
            id: "drawer-1", revision: rev1.revision, digest: rev1.digest)
        try await engine.applyChange(change, cursor: "1", now: now)
        let states = CorpusIndexStateStore(storage: storage)
        let stateBefore = try await states.state(for: "drawer-1")
        let checkpointBefore = try #require(stateBefore)
        #expect(checkpointBefore.revision == rev1.revision)
        #expect(try await engine.appliedFeedCursor() == "1")

        let rev2 = try await store.put("Second revision.", id: "drawer-1", now: now)
        do {
            try await engine.applyChange(change, cursor: "9", now: now)
            Issue.record("Expected staleRevision for a job whose canonical record changed")
        } catch let error as CorpusKitError {
            switch error {
            case .staleRevision:
                break
            default:
                Issue.record("Expected staleRevision, received \(error)")
            }
        }

        let checkpointAfterStale = try await states.state(for: "drawer-1")
        #expect(checkpointAfterStale == checkpointBefore)
        #expect(checkpointAfterStale?.revision == rev1.revision)
        #expect(try await engine.appliedFeedCursor() == "1")

        try await engine.applyChange(
            .upsert(id: "drawer-1", revision: rev2.revision, digest: rev2.digest),
            cursor: "2", now: now)
        let checkpoint = try await states.state(for: "drawer-1")
        #expect(checkpoint?.revision == rev2.revision)
        #expect(checkpoint?.digest == rev2.digest)
        #expect(try await engine.appliedFeedCursor() == "2")
    }

    @Test func replayingTheSameRevisionChangesNoDerivedBytes() async throws {
        let (engine, store, storage) = try await makeStandalone()
        let record = try await store.put("Idempotent content.", id: "drawer-i", now: now)
        let change = CorpusContentChange.upsert(
            id: "drawer-i", revision: record.revision, digest: record.digest)
        try await engine.applyChange(change, cursor: "1", now: now)
        let tables = ["vectors", "corpus_index_state"]
        let before = try await DatabaseInventory.capture(storage: storage, tables: tables)

        try await engine.applyChange(change, cursor: "1", now: now)
        let after = try await DatabaseInventory.capture(storage: storage, tables: tables)
        #expect(before == after)
    }

    @Test func removeClearsDerivedStateAndRecordsCursor() async throws {
        let (engine, store, storage) = try await makeStandalone()
        let record = try await store.put("Removable content.", id: "drawer-r", now: now)
        try await engine.applyChange(
            .upsert(id: "drawer-r", revision: record.revision, digest: record.digest),
            cursor: "1", now: now)
        #expect(try await itemIDs(storage, table: "vectors", column: "item_id") == ["drawer-r"])
        #expect(try await engine.indexedContentIDs() == ["drawer-r"])
        #expect(try await engine.appliedFeedCursor() == "1")

        try await store.remove(id: "drawer-r", now: now)
        // The feed removal clears derived rows and advances the supplied cursor.
        try await engine.applyChange(
            .remove(id: "drawer-r", revision: record.revision), cursor: "2", now: now)

        #expect(try await itemIDs(storage, table: "vectors", column: "item_id").isEmpty)
        #expect(try await engine.indexedContentIDs().isEmpty)
        #expect(try await engine.appliedFeedCursor() == "2")
        #expect(try await engine.recall("removable content", limit: 10, now: now).isEmpty)
    }

    @Test func attachedEngineOpensWithoutContentTablesAndReturnsDrawerIDs() async throws {
        let storage = try makeScratchStorage()
        let configuration = try CorpusContentConfiguration(
            mode: .attached, indexUnit: .wholeContent)
        let textA = "Attached drawer content about llamas."
        let textB = "Another drawer about compilers."
        let source = StaticContentSource(records: [
            CorpusContentRecord(
                id: "drawer-a", revision: 1, digest: CorpusContentDigest.digest(textA),
                text: textA, filedAt: now),
            CorpusContentRecord(
                id: "drawer-b", revision: 1, digest: CorpusContentDigest.digest(textB),
                text: textB, filedAt: now)
        ])
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: source,
            models: [.deterministic])
        try await engine.indexContent(id: "drawer-a", now: now)
        try await engine.indexContent(id: "drawer-b", now: now)

        // Absence from the catalog, not a thrown row read (an undeclared
        // table refuses the read whether or not it exists).
        for table in ["corpus_documents", "chunks", "corpus_metadata", "corpus_passages"] {
            #expect(try await storage.tableExists(table) == false,
                    "Attached storage must not contain \(table)")
        }
        let hits = try await engine.recall("llamas", limit: 10, now: now)
        #expect(hits.first?.id == "drawer-a")
    }

    @Test func engineClaimsItsRepresentations() async throws {
        let (engine, store, storage) = try await makeStandalone()
        try await store.put("Claimed content.", id: "drawer-c", now: now)
        try await engine.indexContent(id: "drawer-c", now: now)

        let claims = VectorRepresentationClaims(storage: storage)
        let claimed = try await claims.claims(consumer: CorpusContentEngine.claimsConsumer)
        #expect(claimed.contains(VectorRepresentationKey(
            modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 0)))
        // Both representation lanes are claimed in every build.
        #expect(claimed.contains(VectorRepresentationKey(
            modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 1)))
    }
}
