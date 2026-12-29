// DrainCheckpointTests.swift
//
// A duty drain defers the WAL checkpoint on every connection it writes
// through. The estate is a SQLite GLK estate provisioned on one storage, the
// shape `mootx01 serve` and `mootx01 drain` wire (`wireGLKSubstores` with the
// estate's own storage), so the connections under test are the product's: the
// estate storage (LocusKit, the Corpus and its shared VectorStore) and the
// queue storage (the duty jobs, their replies and the centroid checkpoint
// rows). Both logs start empty (an outside TRUNCATE checkpoint), the
// span-encode duty is drained to settlement, and then each file's WAL index
// header is read: its log must have grown past SQLite's default 1000-page
// threshold with no checkpoint attempted. One commit by any connection still
// at the default would have attempted a checkpoint (the header's
// `nBackfillAttempted`) and restarted the log.
//
// The drain also counts the span debt only when a batch comes back short: a
// batch that paid a full encoder batch subtracts what it paid from the
// census's count instead of counting the estate again.
//
// Twin of the Rust test `packages/kits/AriaMcpKit/rust/tests/integration/drain_checkpoint_tests.rs`
// (the entry); this case is `wal_checkpoint.rs` in its folder `drain_checkpoint_tests/`. Its span
// drain provisions the same 88 drawers in 2-drawer encoder batches, as this one does:
// 44 batches under the same 64-batch cap.
//
// The room-rollup case is in DrainCheckpointTests+RoomRollup.swift, the fresh-estate
// centroid case in DrainCheckpointTests+FreshCentroids.swift; the helpers in DrainCheckpointTestsSupport.swift.

import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import CorpusKit
@testable import GeniusLocusKit

@Suite("Duty drain checkpoints")
struct DrainCheckpointTests {
    @Test("a span drain never checkpoints at the default threshold on any connection it writes through")
    func spanDrainDefersEveryCheckpoint() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("drain-checkpoint-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let (kit, handle) = try await openDrainEstate(root, drawers: 88, now: Self.now)
        try await kit.provisionEncoderBatch(2, for: handle)
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: Self.now), "span debt is owed")

        // Both logs start empty, so every frame counted below is the drain's.
        // The queue file is the estate's sibling: `<stem>.queue.sqlite`.
        let files = [root.appendingPathComponent("estate.sqlite"), root.appendingPathComponent("estate.queue.sqlite")]
        for db in files {
            // Through PersistenceKit's own SQLite build: a second SQLite
            // library in the process would hold its own POSIX locks on the
            // file. Closing a bulk-write bracket runs wal_checkpoint(TRUNCATE).
            let side = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
                backend: .sqlite(url: db), encryptionConfig: .plaintext))
            try await side.withBulkWrites {}
            await side.close()
            #expect(try walIndex(db).frames == 0, "\(db.lastPathComponent): nothing pins the log; it starts empty")
        }

        var batches = 0
        while true {
            let report = try await kit.drainDuty(.spanEncode, in: handle, now: Self.now)
            batches += 1
            if report.remainingDebt == 0 || batches == 64 { break }
            _ = try await kit.enqueueDuty(.spanEncode, in: handle, now: Self.now)
        }
        #expect(try await kit.dutyDebt(.spanEncode, in: handle, now: Self.now) == 0, "the drain settled in \(batches) batches")
        for db in files {
            let header = try walIndex(db)
            #expect(header.frames > 1_000, "\(db.lastPathComponent): the drain wrote \(header.frames) frames, too few to cross the default threshold")
            #expect(header.backfilled == 0 && header.attempted == 0,
                    "\(db.lastPathComponent): a commit checkpointed \(header.frames) frames at the default threshold during the drain")
        }
        try await kit.close(handle)
    }

    @Test("a full span batch subtracts what it paid from the census; a short one counts")
    func fullBatchSubtractsShortBatchCounts() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("drain-census-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let (kit, handle) = try await openDrainEstate(root, drawers: 200, now: Self.now)
        try await kit.provisionEncoderBatch(16, for: handle)
        // The captured drawers plus the provisioned wings' hint drawers.
        let estate = try await kit.estate(for: handle)
        let owed = try await estate.countSpanIndexDebt()
        _ = try await kit.enqueueDuty(.spanEncode, in: handle, now: Self.now)
        let first = try await kit.drainDuty(.spanEncode, in: handle, now: Self.now)
        #expect(first.unitsPaid == 16)
        // The first answer is a fresh count: the drawers still owed, plus one
        // when the container centroids are owed a fold.
        let counted = first.remainingDebt
        #expect(counted >= owed - 16 && counted <= owed - 16 + 1, "fresh count \(counted) of \(owed) owed")

        // Pay four drawers behind the census's back: the span bit is written
        // without an audit event, so only a fresh count would see them.
        for drawer in try await estate.spanIndexDebtBatch(limit: 4) { _ = try await estate.setSpanIndexed(drawerId: drawer.id, now: Self.now) }
        _ = try await kit.enqueueDuty(.spanEncode, in: handle, now: Self.now)
        let second = try await kit.drainDuty(.spanEncode, in: handle, now: Self.now)
        #expect(second.unitsPaid == 16)
        #expect(second.remainingDebt == counted - 16, "a full batch subtracts what it paid; it does not count")
        #expect(try await estate.countSpanIndexDebt() == owed - 36)

        // The drain carries on until a batch comes back short, which counts
        // fresh, settles the centroids and ends the drain.
        var batches = 2
        while true {
            let report = try await kit.drainDuty(.spanEncode, in: handle, now: Self.now)
            batches += 1
            if report.remainingDebt == 0 || batches == 32 { break }
        }
        #expect(try await estate.countSpanIndexDebt() == 0)
        #expect(try await kit.dutyDebt(.spanEncode, in: handle, now: Self.now) == 0, "settled in \(batches) batches")
        try await kit.close(handle)
    }
}
