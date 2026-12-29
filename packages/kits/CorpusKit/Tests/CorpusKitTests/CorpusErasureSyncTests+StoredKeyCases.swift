// Past 150 lines: the stored fact key cases for CorpusErasureSyncTests's tests; one file keeps the helpers its tests share.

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
    // MARK: - Stored fact key cases

    /// The erased stamp every stored-key case is built against.
    static func erasedStamp() -> HLC {
        HLC(physicalTime: millis(tExpunge), logicalCount: 0, nodeID: 1)
    }

    /// One planted `corpus_erasures` row and what the key check must do with it.
    struct StoredKeyCase: Sendable, CustomTestStringConvertible {
        let name: String
        /// The row as the sender wrote it, every column.
        let values: [String: TypedValue]
        /// True when the row is this source's own fact at its own stamp.
        let accepted: Bool
        /// True when `source_id` is text S, so the same-source reads reach the row.
        /// Otherwise, global reads and `recordErasure`'s requested-key lookup reach it.
        let sameSource: Bool
        var testDescription: String { name }
    }

    /// The valid spellings of S's own key, then each way a row can fail its own
    /// source and stamp. Each refused row is built from the valid erasure row by
    /// one overridden column (or a key of another source or stamp).
    static func storedKeyCases() -> [StoredKeyCase] {
        let stamp = erasedStamp()
        let key = CorpusErasureStore.erasureUUID(for: sourceS, stamp: stamp)
        let base = erasureRow(source: sourceS, stamp: stamp)
        func row(_ overrides: [String: TypedValue]) -> [String: TypedValue] {
            base.merging(overrides) { _, new in new }
        }
        let laterLogical = HLC(physicalTime: stamp.physicalTime, logicalCount: 1, nodeID: stamp.nodeID)
        var cases: [StoredKeyCase] = [
            StoredKeyCase(name: "typed UUID", values: base, accepted: true, sameSource: true),
            StoredKeyCase(name: "upper-case text", values: row(["id": .text(key.uuidString)]),
                          accepted: true, sameSource: true),
            StoredKeyCase(name: "lower-case text", values: row(["id": .text(key.uuidString.lowercased())]),
                          accepted: true, sameSource: true),
            StoredKeyCase(name: "mixed-case text", values: row(["id": .text(mixedCase(key.uuidString))]),
                          accepted: true, sameSource: true),
            StoredKeyCase(name: "typed key of another source",
                          values: row(["id": .uuid(CorpusErasureStore.erasureUUID(for: sourceT, stamp: stamp))]),
                          accepted: false, sameSource: true),
            StoredKeyCase(name: "typed key of another stamp",
                          values: row(["id": .uuid(CorpusErasureStore.erasureUUID(for: sourceS, stamp: laterLogical))]),
                          accepted: false, sameSource: true),
            StoredKeyCase(name: "integer id", values: row(["id": .int(7)]),
                          accepted: false, sameSource: true),
            StoredKeyCase(name: "logical_count past Int32",
                          values: row(["logical_count": .int(Int64(Int32.max) + 1)]),
                          accepted: false, sameSource: true),
            StoredKeyCase(name: "integer source_id", values: row(["source_id": .int(7)]),
                          accepted: false, sameSource: false),
            StoredKeyCase(name: "key of this fact under another source",
                          values: row(["source_id": .text(sourceT)]),
                          accepted: false, sameSource: false)
        ]
        cases += nonCanonicalSpellings(of: key.uuidString).map { spelling in
            StoredKeyCase(name: "text \(spelling)", values: row(["id": .text(spelling)]),
                          accepted: false, sameSource: true)
        }
        return cases
    }

    /// Plant `keyCase` on a live standalone estate (its clock already seeded), read
    /// it as stored, run the accepted or refused reads, then run the unseeded open.
    func checkStoredKey(_ keyCase: StoredKeyCase) async throws {
        let estate = try await makeEstate(on: .inMemory, keyCase.name)
        _ = try await estate.rowStore.insert(table: "corpus_erasures", values: keyCase.values)
        let stored = try await erasureRows(estate)
        try #require(stored.count == 1, "\(keyCase.name): precondition: one planted row, found \(stored.count)")
        #expect(stored[0]["id"] == keyCase.values["id"],
                "\(keyCase.name): the key is held as written, not normalised to a UUID")
        if keyCase.accepted {
            try await assertAcceptedFact(on: estate)
        } else {
            try await assertRefusedFact(keyCase, on: estate)
        }
        try await assertUnseededOpen(keyCase)
    }

    /// A valid planted fact: the public reads return its stamp. Later facts recorded
    /// out of order and then repeated fold to the maximum, one row per distinct key.
    func assertAcceptedFact(on estate: any Storage) async throws {
        let store = CorpusErasureStore(storage: estate)
        let stamp = Self.erasedStamp()
        #expect(try await store.erasureStamp(sourceID: sourceS) == stamp, "the valid fact is the held frontier")
        let initial = try await store.allErasures()
        #expect(initial.map { $0.sourceID } == [sourceS], "the valid fact is listed under its source")
        #expect(initial.map { $0.stamp } == [stamp], "the valid fact is listed at its stamp")

        let low = HLC(physicalTime: Self.millis(Self.tAhead), logicalCount: 1, nodeID: 1)
        let mid = HLC(physicalTime: Self.millis(Self.tAhead), logicalCount: 2, nodeID: 1)
        let high = HLC(physicalTime: Self.millis(Self.tAhead), logicalCount: 3, nodeID: 1)
        #expect(try await store.recordErasure(sourceID: sourceS, stamp: high) == high,
                "the first later fact folds to itself")
        #expect(try await store.recordErasure(sourceID: sourceS, stamp: low) == high,
                "a lower later fact returns the held maximum")
        #expect(try await store.recordErasure(sourceID: sourceS, stamp: mid) == high,
                "a middle later fact returns the held maximum")
        for repeated in [high, low, mid] {
            #expect(try await store.recordErasure(sourceID: sourceS, stamp: repeated) == high,
                    "a repeated fact returns the held maximum")
        }
        #expect(try await store.erasureStamp(sourceID: sourceS) == high, "the frontier stays the maximum")
        let folded = try await store.allErasures()
        #expect(folded.map { $0.stamp } == [stamp, low, mid, high],
                "every distinct fact is listed once, in stamp order")
        let rowCount = try await erasureRows(estate).count
        #expect(rowCount == 4, "one row per distinct fact, found \(rowCount)")
    }

    /// A refused planted row. Every read that reaches it throws the operational
    /// error, and `recordErasure` throws before it inserts, so the rows are unchanged.
    func assertRefusedFact(_ keyCase: StoredKeyCase, on estate: any Storage) async throws {
        let store = CorpusErasureStore(storage: estate)
        let stamp = Self.erasedStamp()
        let before = try await erasureRows(estate).map { $0.values }

        let listError = await thrownError { _ = try await store.allErasures() }
        #expect(isDecodingFailure(listError),
                "\(keyCase.name): allErasures refuses the row, got \(String(describing: listError))")

        let recordError = await thrownError { _ = try await store.recordErasure(sourceID: sourceS, stamp: stamp) }
        #expect(isDecodingFailure(recordError),
                "\(keyCase.name): recordErasure refuses, got \(String(describing: recordError))")
        let after = try await erasureRows(estate).map { $0.values }
        #expect(after == before, "\(keyCase.name): recordErasure inserts nothing and changes no row")

        guard keyCase.sameSource else { return }
        let frontierError = await thrownError { _ = try await store.erasureStamp(sourceID: sourceS) }
        #expect(isDecodingFailure(frontierError),
                "\(keyCase.name): erasureStamp refuses, got \(String(describing: frontierError))")
        for (index, delivery) in CorpusErasureDelivery.allCases.enumerated() {
            let id = foreignID(index + 1)
            let chunk = foreignChunk(id: id, source: sourceS, text: "copy of S",
                                     stamp: HLC(physicalTime: Self.millis(Self.tForeign), logicalCount: 0, nodeID: Self.deviceCNode))
            let writeError = await thrownError { try await deliver("chunks", chunk, to: estate, via: delivery) }
            #expect(isDecodingFailure(writeError),
                    "\(keyCase.name): an inbound chunk via \(delivery) is refused, got \(String(describing: writeError))")
            #expect(try await chunkRow(estate, id: id) == nil,
                    "\(keyCase.name): a chunk refused via \(delivery) writes nothing")
        }
    }

    /// The unseeded clock: the row is planted on a fresh estate, before the first
    /// `Corpus` init creates and seeds its clock. A valid row opens the estate; a
    /// refused row fails the open with the same operational error.
    func assertUnseededOpen(_ keyCase: StoredKeyCase) async throws {
        let fresh = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await fresh.migrate(to: CorpusErasureStore.schemaDeclaration)
        _ = try await fresh.rowStore.insert(table: "corpus_erasures", values: keyCase.values)
        let openError = await thrownError { _ = try await Corpus(storage: fresh) }
        if keyCase.accepted {
            #expect(openError == nil, "\(keyCase.name): a valid fact opens the estate, got \(String(describing: openError))")
        } else {
            #expect(isDecodingFailure(openError),
                    "\(keyCase.name): the unseeded open is refused, got \(String(describing: openError))")
        }
    }
}
