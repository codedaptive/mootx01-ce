// Past 150 lines: erasure-sync cases T1 and O2, two long scenario tests (table-name spelling through the seam, the outbound payload drop) on the suite's shared devices; the suite's files follow the spec's numbering.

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
    // MARK: T1 (round 6: a table name in another letter case meets the same rule)

    /// T1: SQLite resolves a table name in any letter case, so the seam
    /// matches `chunks` and `corpus_erasures` in any ASCII case on every
    /// sync-tagged write, applies the same rule, and writes under the
    /// canonical lower-case name. On a SQLite estate B holding S's erasure E,
    /// a scrubbed chunk H of S, a chunk M of S stamped after E, and a chunk of
    /// T (never erased):
    /// - H redelivered with replacement text and hash, upserted via `"CHUNKS"`
    ///   (conflict `["id"]`) and inserted via `"Chunks"`, returns normally and
    ///   is unchanged (write-once);
    /// - a new chunk of S stamped before E, upserted via `"CHUNKS"` or inserted
    ///   via `"Chunks"`, is stored scrubbed under the table `chunks` (the
    ///   erasure rule);
    /// - a new chunk of T upserted via `"CHUNKS"` with conflict
    ///   `["source_id"]` is stored beside the held one (the `id` target);
    /// - an erasure of S below E, upserted via `"CORPUS_ERASURES"` or inserted
    ///   via `"Corpus_Erasures"`, leaves E; one above M's stamp, upserted via
    ///   `"CORPUS_ERASURES"`, raises the stamp and scrubs M (the merge rule);
    /// - `deleteSync` via `"Corpus_Erasures"` returns 0 and the erasure stays.
    /// The setup writes use the canonical names.
    @Test func t1TableNameSpellingCannotBypassTheGuards() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let b = try await makeDevice("t1", prefix: "corpus-erasure-").storage
            let seam = CorpusKitSync.inboundStorage(wrapping: b)
            // One sync-tagged write through the seam naming `table`: the
            // handle it returns, or the error it throws.
            func send(_ table: String, _ values: [String: TypedValue], via delivery: CorpusErasureDelivery,
                      conflictColumns: [String] = ["id"]) async -> (value: RowHandle?, error: (any Error)?) {
                await outcome {
                    switch delivery {
                    case .upsert:
                        return try await seam.rowStore.upsertSync(
                            table: table, values: values, conflictColumns: conflictColumns)
                    case .insert:
                        return try await seam.rowStore.insertSync(table: table, values: values)
                    }
                }
            }

            let e = HLC(physicalTime: Self.millis(tExpunge), logicalCount: 0, nodeID: 1)
            let below = HLC(physicalTime: e.physicalTime - 1, logicalCount: 0, nodeID: Self.deviceCNode)
            let above = HLC(physicalTime: e.physicalTime + 1, logicalCount: 0, nodeID: Self.deviceCNode)
            try await deliver("corpus_erasures", Self.erasureRow(source: sourceS, stamp: e), to: b)
            let heldID = foreignID(1)
            try await deliver("chunks", foreignChunk(id: heldID, source: sourceS, text: "late copy from C",
                                                     stamp: below), to: b)
            let heldRow = try #require(try await chunkRow(b, id: heldID), "precondition: H is held")
            try #require(isScrubbed(heldRow), "precondition: H, stamped before E, is held scrubbed")
            let held = heldRow.values
            let afterID = foreignID(2)
            try await deliver("chunks", foreignChunk(id: afterID, source: sourceS, text: "written after E",
                                                     stamp: above), to: b)
            try #require(try await chunkRow(b, id: afterID)?["text"] == .text("written after E"),
                         "precondition: M, stamped after E, is held with its text")
            let heldTID = foreignID(3)
            try await deliver("chunks", foreignChunk(id: heldTID, source: sourceT, text: "held chunk of T",
                                                     stamp: below), to: b)
            let heldT = try #require(try await chunkRow(b, id: heldTID), "precondition: T's chunk is held").values

            // Write-once: H with replacement text, a fresh hash and a stamp
            // after E (coverage alone would admit it).
            var replacement = foreignChunk(id: heldID, source: sourceS, text: "replacement text", stamp: above)
            replacement["content_hash"] = .blob(Data(repeating: 0xD4, count: 32))
            for (table, delivery) in [("CHUNKS", CorpusErasureDelivery.upsert), ("Chunks", .insert)] {
                let sent = await send(table, replacement, via: delivery)
                #expect(sent.error == nil,
                        "H redelivered via \(delivery) to \(table) returns normally, got \(String(describing: sent.error))")
                #expect(try await chunkRow(b, id: heldID)?.values == held,
                        "H redelivered via \(delivery) to \(table) stays scrubbed, no column changed")
            }

            // The erasure rule: a new chunk of S stamped before E.
            for (n, table, delivery) in [(4, "CHUNKS", CorpusErasureDelivery.upsert), (5, "Chunks", .insert)] {
                let id = foreignID(n)
                let sent = await send(table, foreignChunk(id: id, source: sourceS, text: "late copy \(n)",
                                                          stamp: below), via: delivery)
                #expect(sent.error == nil,
                        "a covered chunk via \(delivery) to \(table) returns normally, got \(String(describing: sent.error))")
                #expect(sent.value?.table == "chunks",
                        "a covered chunk via \(delivery) to \(table) is written under the canonical name")
                let row = try await chunkRow(b, id: id)
                #expect(row.map(isScrubbed) == true,
                        "a covered chunk via \(delivery) to \(table) is stored scrubbed")
            }

            // The `id` conflict target: a new chunk of T sent with `["source_id"]`.
            let newTID = foreignID(6)
            let sentT = await send("CHUNKS", foreignChunk(id: newTID, source: sourceT, text: "new chunk of T",
                                                          stamp: above),
                                   via: .upsert, conflictColumns: ["source_id"])
            #expect(sentT.error == nil,
                    "a new chunk of T via CHUNKS with [source_id] returns normally, got \(String(describing: sentT.error))")
            #expect(try await chunkRow(b, id: newTID)?["text"] == .text("new chunk of T"),
                    "the new chunk of T is stored with its text")
            #expect(try await chunkRow(b, id: heldTID)?.values == heldT, "the held chunk of T is unchanged")

            // The merge rule: a lower stamp leaves E.
            let lower = HLC(physicalTime: Self.millis(tIngest), logicalCount: 0, nodeID: 2)
            for (table, delivery) in [("CORPUS_ERASURES", CorpusErasureDelivery.upsert), ("Corpus_Erasures", .insert)] {
                let sent = await send(table, Self.erasureRow(source: sourceS, stamp: lower), via: delivery)
                #expect(sent.error == nil,
                        "a lower erasure via \(delivery) to \(table) returns normally, got \(String(describing: sent.error))")
                #expect(try await heldErasureStamp(b, source: sourceS) == e,
                        "a lower erasure via \(delivery) to \(table) leaves the held stamp")
            }
            // A higher stamp raises it and scrubs M, which it newly covers.
            let raised = HLC(physicalTime: above.physicalTime, logicalCount: 1, nodeID: 1)
            let sentRaised = await send("CORPUS_ERASURES", Self.erasureRow(source: sourceS, stamp: raised), via: .upsert)
            #expect(sentRaised.error == nil,
                    "a higher erasure via CORPUS_ERASURES returns normally, got \(String(describing: sentRaised.error))")
            #expect(try await heldErasureStamp(b, source: sourceS) == raised, "the higher stamp is stored")
            let m = try await chunkRow(b, id: afterID)
            #expect(m.map(isScrubbed) == true, "the raised stamp scrubs M")
            #expect(try await rootIsNull(b, source: sourceS), "no unscrubbed chunk of S remains: the root is NULL")

            // No erasure delete.
            let deleted = await outcome {
                try await seam.rowStore.deleteSync(table: "Corpus_Erasures", where: .isTrue)
            }
            #expect(deleted.error == nil,
                    "deleteSync via Corpus_Erasures returns normally, got \(String(describing: deleted.error))")
            #expect(deleted.value == 0,
                    "deleteSync via Corpus_Erasures deletes nothing, got \(String(describing: deleted.value))")
            #expect(try await erasureRows(b).count == 3, "all three immutable erasure facts remain")
            #expect(try await heldErasureStamp(b, source: sourceS) == raised, "the erasure stamp is unchanged")
        }
    }

    // MARK: § 14 O2: the outbound payload drop

    /// O2: expunge drops every queued outbound `chunks` entry of the erased
    /// source from both ConvergenceKit outboxes, `_ck_outbox` and
    /// `_fed_outbox`, in its own transaction. Another source's chunk entries
    /// and the queued `corpus_erasures` entry stay queued. Each outbox is
    /// declared through its public route (`CKSideSchema.ensure(storage:)`;
    /// a Federation engine's `enable` then `disable`), and the entries carry
    /// chunk text, as an engine's observer would have queued them for the
    /// chunks ingest wrote. The Federation outbox also holds one S key in the
    /// lower-case spelling the Rust port writes; it goes too.
    @Test func o2ExpungeDropsTheSourcesQueuedChunkPayloads() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let a = try await makeDevice("o2", prefix: "corpus-erasure-")
            let sRows = try await ingestS(on: a)
            try await a.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            let tRows = try await chunkRows(a.storage, source: sourceT)
            try #require(!tRows.isEmpty, "ingest of T wrote no chunk rows")
            let sKeys = try sRows.map { try #require(rowUUID($0["id"]), "an S chunk id reads as a UUID") }
            let tKeys = try tRows.map { try #require(rowUUID($0["id"]), "a T chunk id reads as a UUID") }
            let erasureKey = CorpusErasureStore.erasureUUID(for: sourceS,
                stamp: HLC(physicalTime: Self.millis(tExpunge), logicalCount: 0, nodeID: 1))

            let cloudKitSchema = O2CloudKitSchemaEngine()
            try await CorpusKitSync.enable(engine: cloudKitSchema, kind: .cloudKit,
                manifest: CorpusKitSync.manifest(zoneIdentifier: "o2"), storage: a.storage)
            try await cloudKitSchema.disable()
            let engine = FederationSyncEngine()
            try await CorpusKitSync.enable(engine: engine, kind: .federation,
                manifest: CorpusKitSync.manifest(zoneIdentifier: "o2"), storage: a.storage)
            try await engine.disable()

            let wire = Data(HLC(physicalTime: Self.millis(tIngest), logicalCount: 0, nodeID: 1).wireBytes)
            let enqueuedAt = "2027-01-15T08:00:00Z"
            func payload(_ text: String) -> Data { Data("{\"text\":\"\(text)\"}".utf8) }
            func queue(_ tableName: String, _ rowKey: String, _ text: String) async throws {
                try await OutboxStore.append(
                    entry: OutboxEntry(id: UUID(), tableName: tableName, rowKey: rowKey, event: .insert,
                                       valuesData: payload(text), hlcWireBytes: wire, enqueuedAt: enqueuedAt),
                    to: a.storage)
                try await FedOutboxStore.append(
                    entry: FedOutboxEntry(id: UUID(), tableName: tableName, rowKey: rowKey,
                                          hlcWireBytes: wire, payload: payload(text), enqueuedAt: enqueuedAt),
                    to: a.storage, table: FederationSyncEngine.outboxTable)
            }
            for key in sKeys { try await queue("chunks", key.uuidString, textS) }
            for key in tKeys { try await queue("chunks", key.uuidString, textT) }
            try await queue("corpus_erasures", erasureKey.uuidString, "")
            try await FedOutboxStore.append(
                entry: FedOutboxEntry(id: UUID(), tableName: "chunks", rowKey: sKeys[0].uuidString.lowercased(),
                                      hlcWireBytes: wire, payload: payload(textS), enqueuedAt: enqueuedAt),
                to: a.storage, table: FederationSyncEngine.outboxTable)

            // The queued (table_name, row_key) pairs of `outbox`, keys as UUIDs.
            func queued(_ outbox: String) async throws -> [(table: String, key: UUID?)] {
                try await a.storage.rowStore.query(table: outbox, where: .isTrue).map { row in
                    let table: String
                    if case .text(let name) = row["table_name"] { table = name } else { table = "" }
                    let key: UUID?
                    if case .text(let text) = row["row_key"] { key = UUID(uuidString: text) } else { key = nil }
                    return (table, key)
                }
            }
            let outboxes = [CKSideSchema.outboxTable, FederationSyncEngine.outboxTable]
            for outbox in outboxes {
                let before = try await queued(outbox)
                try #require(before.contains { $0.table == "chunks" && $0.key.map(sKeys.contains) == true },
                             "precondition: \(outbox) holds S's chunk entries")
            }

            try await a.corpus.expunge(sourceID: sourceS, now: tExpunge)

            for outbox in outboxes {
                let after = try await queued(outbox)
                let sLeft = after.filter { $0.table == "chunks" && $0.key.map(sKeys.contains) == true }
                #expect(sLeft.isEmpty, "\(outbox) keeps no chunks entry of S, found \(sLeft.count)")
                let tLeft = Set(after.filter { $0.table == "chunks" }.compactMap(\.key)).intersection(tKeys)
                #expect(tLeft == Set(tKeys), "\(outbox) keeps every chunks entry of T")
                #expect(after.contains { $0.table == "corpus_erasures" && $0.key == erasureKey },
                        "\(outbox) keeps the queued corpus_erasures entry")
            }
        }
    }
}
