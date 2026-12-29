// CorpusErasurePhaseBReAddTests.swift
//
// The S-249 re-add gates and the S-256 fence gate of CorpusErasurePhaseBTests,
// run on devices that are standalone `Corpus` estates on their own on-disk
// SQLite file. Delivery to a device is what a sync engine does today: the row
// goes through `CorpusKitSync.inboundStorage(wrapping:)` as an `upsertSync` on
// `id`. A sender's rows are read from its storage, as sent.
//
// Ingest emits corpuskit.* metrics, so every test that ingests holds
// GlobalTestLock.shared.

import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing

@testable import CorpusKit

// MARK: - Suite

@Suite("CorpusErasurePhaseB re-add and fence", .serialized, .scratchDirectory)
struct CorpusErasurePhaseBReAddTests {

    /// Local expunge, then identical text re-added on the same device: the
    /// re-add takes a new id and retrieves its text; the old id stays scrubbed.
    @Test func s249ReAddAfterLocalExpungeTakesANewIdentity() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("s249-local", prefix: "corpus-erasure-phase-b-")
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let oldIDs = uuidSet(try await chunkRows(device.storage, source: sourceS))
            try #require(!oldIDs.isEmpty, "ingest wrote no chunk rows")
            let before = try await recallHits(device.corpus, "glaciers")
            try #require(!before.isEmpty, "precondition: the text is recallable before the erasure")

            try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tReingest)

            try await expectReAddTakesNewIdentity(device, text: textS, oldIDs: oldIDs)
            let hits = try await recallHits(device.corpus, "glaciers")
            #expect(hits.contains { $0.chunk.sourceID == sourceS && $0.chunk.text == textS },
                    "the re-added text is not retrievable through recall")
        }
    }

    /// A device that received the erasure re-adds identical text: the text
    /// is stored under a new id, and the receiver's own old rows stay scrubbed.
    @Test func s249ReAddAfterReceivingTheErasureTakesANewIdentity() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let sender = try await makeDevice("s249-recv-sender", prefix: "corpus-erasure-phase-b-")
            let receiver = try await makeDevice("s249-recv-receiver", prefix: "corpus-erasure-phase-b-")
            try await sender.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await receiver.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let oldIDs = uuidSet(try await chunkRows(receiver.storage, source: sourceS))
            try #require(!oldIDs.isEmpty, "receiver ingest wrote no chunk rows")

            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
            try await shipErasures(from: sender, to: receiver)
            try await receiver.corpus.ingest(textS, sourceID: sourceS, now: tReingest)

            try await expectReAddTakesNewIdentity(receiver, text: textS, oldIDs: oldIDs)
        }
    }

    /// S-256 and S-259: an expunge fences every covered chunk key in the
    /// Federation fence table, for an engine initialised but disabled. Each key
    /// binds two text spellings and the table name is one more bind, so the fence
    /// writes 449 keys per statement to stay within 900 binds; 450 keys are the
    /// fewest that make it chunk. The 450 chunk rows are written through the
    /// public `BundleStore.insert`, stamped below the expunge instant so the
    /// expunge covers them. Declared through the existing public route:
    /// `CKSideSchema.ensure`, then the Federation engine's own enable and disable.
    @Test func s256FenceCoversEveryChunkKeyPastTheBindLimit() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("s256-fence", prefix: "corpus-erasure-phase-b-")
            let chunks = (0..<450).map { index in
                Chunk(sourceID: sourceS, startOffset: index, length: 1,
                      text: "Glacier survey number \(index) of the valley.",
                      hlc: HLC(physicalTime: EpochMillis.from(tIngest), logicalCount: Int32(index), nodeID: 1))
            }
            try await BundleStore(storage: device.storage).insert(chunks, now: tIngest)
            let rows = try await chunkRows(device.storage, source: sourceS)
            let keys = rows.compactMap { uuidValue($0["id"]) }
            try #require(keys.count == 450, "precondition: \(keys.count) chunk rows, expected 450")

            let engine = FederationSyncEngine()
            try await CorpusKitSync.enable(engine: engine, kind: .federation,
                manifest: CorpusKitSync.manifest(zoneIdentifier: "s256"), storage: device.storage)
            try await engine.disable()
            try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)

            let fenceRows = try await device.storage.rowStore.query(
                table: FederationSyncEngine.outboundFenceTable, where: nil, orderBy: [], limit: nil, offset: nil)
            let fenced: Set<UUID> = Set(fenceRows.compactMap { row -> UUID? in
                guard case let .text(table)? = row["table_name"], table == "chunks",
                      case let .text(key)? = row["row_key"] else { return nil }
                return UUID(uuidString: key)
            })
            let missing = Set(keys).subtracting(fenced)
            #expect(missing.isEmpty, "\(missing.count) of 450 covered chunk keys were not fenced")
        }
    }
}
