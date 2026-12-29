// Past 150 lines: erasure-sync cases K1, K2 and M2 (typed key storage, the expunge's one transaction, the upsert conflict on id), four tests, three of them argument tables; the suite's files follow the spec's numbering.

import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing

@testable import CorpusKit

extension CorpusErasureSyncTests {
    // MARK: K1 (round 4: an accepted chunk or erasure key is stored as the typed UUID)

    /// K1 (a): chunks of S keyed by the canonical text of their UUID in lower
    /// and in mixed case arrive uncovered (B holds no erasure yet), then an
    /// erasure covering them arrives (a peer's, or B's own expunge). No stored
    /// row of S keeps its text or content hash, read through a raw SQLite
    /// connection as well as through the storage (whose UUID reads parse any
    /// case and so cannot see a stored spelling), and S's root is NULL. Each
    /// stored key is the text a typed UUID is stored as (`uuidString`): one
    /// encoding, whatever spelling arrived.
    @Test(arguments: CorpusErasureDelivery.allCases, CoveringErasure.allCases)
    func k1TextSpelledChunkKeysAreStoredTypedAndScrubbed(delivery: CorpusErasureDelivery,
                                                         covering: CoveringErasure) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let b = try await makeDevice("k1a", prefix: "corpus-erasure-")
            let stampC = HLC(physicalTime: Self.millis(Self.tForeign), logicalCount: 0, nodeID: Self.deviceCNode)
            let spelled: [(id: UUID, spelling: String)] = [
                (letteredID(1), letteredID(1).uuidString.lowercased()),
                (letteredID(2), Self.mixedCase(letteredID(2).uuidString))
            ]
            for (index, chunk) in spelled.enumerated() {
                var values = foreignChunk(id: chunk.id, source: sourceS, text: "secret \(index)", stamp: stampC)
                values["id"] = .text(chunk.spelling)
                try await deliver("chunks", values, to: b.storage, via: delivery)
            }
            let held = try rawChunks(b.url, source: sourceS)
            try #require(held.count == spelled.count, "precondition: one row per delivered chunk")
            for row in held {
                try #require(row.text?.isEmpty == false, "precondition: uncovered on arrival, held with text")
            }

            switch covering {
            case .inbound:
                let erasure = HLC(physicalTime: Self.millis(tExpunge), logicalCount: 0, nodeID: 1)
                try await deliver("corpus_erasures", Self.erasureRow(source: sourceS, stamp: erasure), to: b.storage)
            case .localExpunge:
                try await b.corpus.expunge(sourceID: sourceS, now: tExpunge)
            }

            let stored = try rawChunks(b.url, source: sourceS)
            #expect(stored.count == spelled.count)
            for row in stored {
                #expect(row.text == "", "the stored row keyed \(row.id) keeps its text (\(covering))")
                #expect(row.contentHash == nil, "the stored row keyed \(row.id) keeps its content hash (\(covering))")
            }
            #expect(Set(stored.map(\.id)) == Set(spelled.map { $0.id.uuidString }),
                    "every key is stored as the typed UUID, not the spelling received")
            for row in try await chunkRows(b.storage, source: sourceS) {
                #expect(isScrubbed(row))
            }
            #expect(try await rootIsNull(b.storage, source: sourceS))
        }
    }

    /// K1 (b): a chunk of T delivered under one spelling of its key (typed, or
    /// canonical text in upper, lower or mixed case), then redelivered under
    /// every other spelling with changed text and content hash, is exactly one
    /// stored row holding what arrived first: write-once matches the key
    /// whatever spelling either write used, and every stored chunk key is the
    /// typed UUID's text (read on a raw connection). The erasure half: an
    /// erasure of S sent under each spelling of its key, at rising stamps, is
    /// one row under the typed key holding the maximum stamp.
    @Test(arguments: CorpusErasureDelivery.allCases)
    func k1RedeliveryUnderAnotherSpellingIsWriteOnce(delivery: CorpusErasureDelivery) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let b = try await makeDevice("k1b", prefix: "corpus-erasure-")
            let stampT = HLC(physicalTime: Self.millis(Self.tForeign), logicalCount: 0, nodeID: Self.deviceCNode)
            let spellings: [(name: String, key: @Sendable (UUID) -> TypedValue)] = [
                ("typed", { .uuid($0) }),
                ("upper", { .text($0.uuidString) }),
                ("lower", { .text($0.uuidString.lowercased()) }),
                ("mixed", { .text(Self.mixedCase($0.uuidString)) })
            ]
            for (index, first) in spellings.enumerated() {
                let id = letteredID(index + 1)
                var values = foreignChunk(id: id, source: sourceT, text: "first, \(first.name)", stamp: stampT)
                values["id"] = first.key(id)
                try await deliver("chunks", values, to: b.storage, via: delivery)
                for other in spellings where other.name != first.name {
                    var changed = foreignChunk(id: id, source: sourceT, text: "changed, \(other.name)", stamp: stampT)
                    changed["id"] = other.key(id)
                    changed["content_hash"] = .blob(Data(repeating: 0x5A, count: 32))
                    try await redeliver("chunks", changed, to: b.storage, via: delivery)
                }
                let rows = try rawChunks(b.url, source: sourceT).filter { UUID(uuidString: $0.id) == id }
                #expect(rows.count == 1, "first delivered \(first.name): one row for the key, found \(rows.count)")
                #expect(rows.first?.text == "first, \(first.name)", "the first delivery's text is kept")
                #expect(rows.first?.contentHash == Self.foreignHash, "the first delivery's content hash is kept")
            }
            let held = try rawChunks(b.url, source: sourceT)
            #expect(held.count == spellings.count, "one stored row per key")
            #expect(held.allSatisfy { UUID(uuidString: $0.id)?.uuidString == $0.id },
                    "every chunk key is stored as the typed UUID, not the spelling received")

            // Each immutable stamp has a distinct key. Deliver every spelling of
            // each fact: none may create a second encoding or overwrite a fact.
            var expected = Set<String>()
            for (logical, first) in zip(Int32(0)..., spellings) {
                let stamp = HLC(physicalTime: Self.millis(tExpunge), logicalCount: logical, nodeID: 2)
                let key = CorpusErasureStore.erasureUUID(for: sourceS, stamp: stamp)
                expected.insert(key.uuidString)
                var values = Self.erasureRow(source: sourceS, stamp: stamp)
                values["id"] = first.key(key)
                try await deliver("corpus_erasures", values, to: b.storage, via: delivery)
                for spelling in spellings {
                    values["id"] = spelling.key(key)
                    try await redeliver("corpus_erasures", values, to: b.storage, via: delivery)
                }
            }
            #expect(try await erasureRows(b.storage).count == spellings.count, "one immutable fact per stamp")
            #expect(try await heldErasureStamp(b.storage, source: sourceS)
                        == HLC(physicalTime: Self.millis(tExpunge), logicalCount: 3, nodeID: 2),
                    "the folded frontier is the maximum stamp")
            #expect(Set(try rawErasureIDs(b.url)) == expected,
                    "every fact key is stored as the typed UUID, not the spelling received")
        }
    }

    // MARK: K2 (round 4: the expunge rolls back with a failed scrub)

    /// K2: `expunge` writes the erasure row, the scrub and the root in one
    /// transaction. A trigger installed through a second connection refuses
    /// every `chunks` update, so the scrub fails inside the expunge: the
    /// expunge throws, no erasure row is left, every S chunk keeps its text
    /// and content hash, the root is unchanged, and S is not taken out of
    /// recall (no `removed_sources` row; the removal runs after the
    /// transaction).
    @Test func k2ExpungeIsOneTransactionWithTheScrub() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let a = try await makeDevice("k2", prefix: "corpus-erasure-")
            let before = try await ingestS(on: a)
            let rootBefore = try await merkleRootColumn(a.storage, source: sourceS)
            try #require(!isNull(rootBefore), "precondition: S has a root before the expunge")

            try rawExecute(a.url, "CREATE TRIGGER k2_refuse_scrub BEFORE UPDATE ON chunks "
                           + "BEGIN SELECT RAISE(ABORT, 'k2: scrub refused'); END;")
            let error = await thrownError { try await a.corpus.expunge(sourceID: sourceS, now: tExpunge) }
            try rawExecute(a.url, "DROP TRIGGER k2_refuse_scrub;")

            #expect(error != nil, "the refused scrub fails the expunge")
            #expect(try await erasureRows(a.storage).isEmpty, "the erasure row rolled back with the refused scrub")
            let after = try await chunkRows(a.storage, source: sourceS)
            #expect(byKey(after) == byKey(before), "no chunk of S changed")
            #expect(try await merkleRootColumn(a.storage, source: sourceS) == rootBefore, "the root is unchanged")
            #expect(try await removedAt(a.storage, source: sourceS) == nil, "S stays in recall")
        }
    }

    // MARK: M2 (round 5: a chunk or erasure upsert conflicts on `id`)

    /// M2: the seam conflicts a `chunks` or `corpus_erasures` upsert on `id`,
    /// whatever `conflictColumns` the caller passes, so no caller-chosen
    /// target can select another held row and replace it. B holds a chunk of
    /// T (never erased, so only the conflict target is under test); a new-id
    /// chunk of T sent with `["source_id"]` or `[]` returns normally and is
    /// stored beside it, and the held chunk keeps every column. B holds S's
    /// erasure; an erasure of U (a new key, a source with no chunks) sent the
    /// same way is stored beside it with S's unchanged. Lower and higher S
    /// stamps append facts without changing the first S row; only the folded
    /// frontier advances. On InMemory and SQLite.
    /// Rust twins: `m2_upsert_conflicts_on_id_whatever_the_caller_names_for_chunks` and `m2_upsert_conflicts_on_id_whatever_the_caller_names_for_erasures`.
    @Test(arguments: CorpusErasureBackend.allCases, CallerConflictTarget.allCases)
    func m2UpsertConflictsOnIDWhateverTheCallerNames(backend: CorpusErasureBackend,
                                                      target: CallerConflictTarget) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let b = try await makeEstate(on: backend, "m2")
            let seam = CorpusKitSync.inboundStorage(wrapping: b)
            func upsert(_ table: String, _ values: [String: TypedValue]) async -> (any Error)? {
                await thrownError {
                    _ = try await seam.rowStore.upsertSync(
                        table: table, values: values, conflictColumns: target.columns)
                }
            }

            let heldID = foreignID(1)
            try await deliver(
                "chunks",
                foreignChunk(id: heldID, source: sourceT, text: "held chunk of T",
                             stamp: HLC(physicalTime: Self.millis(Self.tForeign), logicalCount: 0, nodeID: Self.deviceCNode)),
                to: b)
            let heldChunk = try #require(try await chunkRow(b, id: heldID), "precondition: the chunk is held").values
            let newID = foreignID(2)
            let chunkError = await upsert("chunks", foreignChunk(
                id: newID, source: sourceT, text: "new chunk of T",
                stamp: HLC(physicalTime: Self.millis(Self.tForeign), logicalCount: 1, nodeID: Self.deviceCNode)))
            #expect(chunkError == nil,
                    "a new-id chunk sent with \(target.columns) returns normally, got \(String(describing: chunkError))")
            #expect(try await chunkRow(b, id: heldID)?.values == heldChunk, "the held chunk of T is unchanged")
            let newChunk = try await chunkRow(b, id: newID)
            #expect(newChunk?["text"] == .text("new chunk of T"), "the new chunk is stored with its text")
            #expect(newChunk?["content_hash"] == .blob(Self.foreignHash), "the new chunk is stored with its content hash")
            #expect(try await chunkRows(b, source: sourceT).count == 2, "both chunks of T are held")

            let sourceU = "source-U"
            let heldS = HLC(physicalTime: Self.millis(tExpunge), logicalCount: 0, nodeID: 1)
            try await deliver("corpus_erasures", Self.erasureRow(source: sourceS, stamp: heldS), to: b)
            let stampU = HLC(physicalTime: Self.millis(tExpunge), logicalCount: 0, nodeID: 2)
            let erasureError = await upsert("corpus_erasures", Self.erasureRow(source: sourceU, stamp: stampU))
            #expect(erasureError == nil,
                    "a new-key erasure sent with \(target.columns) returns normally, got \(String(describing: erasureError))")
            #expect(try await heldErasureStamp(b, source: sourceS) == heldS, "S's held erasure is unchanged")
            #expect(try await heldErasureStamp(b, source: sourceU) == stampU, "U's erasure is stored")

            let raised = HLC(physicalTime: Self.millis(tExpunge), logicalCount: 1, nodeID: 1)
            let sends: [(name: String, sent: HLC, stored: HLC)] = [
                ("lower", HLC(physicalTime: Self.millis(tIngest), logicalCount: 0, nodeID: 1), heldS),
                ("higher", raised, raised)
            ]
            for send in sends {
                let error = await upsert("corpus_erasures", Self.erasureRow(source: sourceS, stamp: send.sent))
                #expect(error == nil,
                        "\(send.name): S's erasure sent with \(target.columns) returns normally, got \(String(describing: error))")
                #expect(try await heldErasureStamp(b, source: sourceS) == send.stored,
                        "\(send.name): S's erasure moves only by the merge rule")
                #expect(try await heldErasureStamp(b, source: sourceU) == stampU,
                        "\(send.name): U's erasure is unchanged")
            }
            #expect(try await erasureRows(b).count == 4, "three immutable S facts and one U fact")
            let facts = try await erasureRows(b)
            #expect(facts.contains { stamp(of: $0) == heldS && $0["source_id"] == .text(sourceS) },
                    "the first S fact remains unchanged")
        }
    }
}
