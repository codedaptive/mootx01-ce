// CorpusChunkClockTests.swift
//
// Tests for the HLC stamps the 1.0 `Corpus` surface persists into `chunks`.
//
// Tests ingest through shipped paths (`Corpus.init`, `Corpus.ingest`,
// `Corpus.ingestBatch`, internal `Corpus.ingestBatchImport`), then read persisted
// rows through the public `BundleStore.allChunks()` path. No two chunks may
// share a packed HLC (`hlc.packed`). The fixed-instant fixtures also require the
// caller's physical time in every persisted stamp.
//
// Storage is on-disk SQLite. Each stamp is stored at full width in the
// `physical_time`, `logical_count` and `node_id` columns, so a read returns the
// stamp the caller's instant produced, whatever its magnitude. The two reopen tests
// release the first storage instance and open a new one on the same file, so the
// clock reseeds from the persisted columns: once at a present-day instant, and once
// with rows past 2^40 ms, where the seed must be the greatest stored stamp.
//
// INTELLECTUS LOCK: every test calls Corpus.ingest or Corpus.ingestBatch, which emit
// corpuskit.ingest.* metrics, so each holds GlobalTestLock.shared for its duration.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing

@testable import CorpusKit

/// The caller instant for the fixed-instant fixtures: 979_307_200_000 ms since the epoch.
private let clockFixedInstant = Date(timeIntervalSinceReferenceDate: 1_000_000)

/// The physical time a correct chunk stamp carries: the caller's instant in
/// epoch milliseconds, the same conversion the ingest queue uses.
private let clockFixedPhysical: Int64 = EpochMillis.from(clockFixedInstant)

/// One sentence of about 85 characters. Repeated, it makes a document that the
/// chunker splits into more than one chunk.
private let clockSentence =
    "Every persisted chunk carries the caller instant as its hybrid logical clock stamp. "

/// Reads every persisted chunk through the public BundleStore read path, the
/// path a consumer uses to read stamps back.
private func persistedChunks(on storage: any Storage) async throws -> [Chunk] {
    try await BundleStore(storage: storage).allChunks()
}

/// A configuration for a scratch SQLite estate file. Each `SQLiteStorage` built
/// from it is a new storage instance on the same file, so a test can release
/// one and reopen the estate with no resident clock left behind.
private func reopenableSQLiteEstate() -> EstateConfiguration {
    let url = TestScratch.directory.appendingPathComponent("corpus-clock-reopen-\(UUID().uuidString).sqlite3")
    return EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0))
}

/// The caller instant for an epoch-millisecond value, so a test states its instants
/// in the same units the stamps carry.
private func epochInstant(_ milliseconds: Int64) -> Date {
    Date(timeIntervalSince1970: Double(milliseconds) / 1000)
}

/// The persisted stamps, sorted by source, for expectation messages.
private func describe(_ rows: [Chunk]) -> String {
    rows.sorted { $0.sourceID < $1.sourceID }.map {
        "\($0.sourceID)=(\($0.hlc.physicalTime),\($0.hlc.logicalCount),\($0.hlc.nodeID)) packed=\($0.hlc.packed)"
    }.joined(separator: "; ")
}

/// Assertion (a): every persisted chunk's physical time is the caller's instant.
private func expectFixedPhysical(_ chunks: [Chunk], context: String) {
    for chunk in chunks {
        #expect(
            chunk.hlc.physicalTime == clockFixedPhysical,
            "\(context): chunk \(chunk.sourceID) has physical \(chunk.hlc.physicalTime), expected the caller instant \(clockFixedPhysical)"
        )
    }
}

/// Assertion (b): no two persisted chunks share a packed HLC.
private func expectDistinctPacked(_ chunks: [Chunk], context: String) {
    let packed = chunks.map { $0.hlc.packed }
    let distinct = Set(packed).count
    #expect(
        distinct == packed.count,
        "\(context): \(packed.count - distinct) persisted chunk stamp(s) equal an earlier stamp"
    )
}

@Suite("Corpus chunk clock", .serialized, .scratchDirectory)
struct CorpusChunkClockTests {

    /// One ingest of a document that the chunker splits into two chunks. Each
    /// persisted chunk must carry the caller's instant (assertion a).
    ///
    /// The document is about 1,190 characters, so the chunker emits more than one
    /// chunk and the stamp is taken more than once in a single call. The count
    /// check guards the fixture: without two chunks the loop would pass vacuously.
    @Test func fixedCallerInstantReachesPersistedChunkStamp() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            let corpus = try await Corpus(storage: storage)
            try await corpus.ingest(
                String(repeating: clockSentence, count: 14),
                sourceID: "doc-clock-long",
                now: clockFixedInstant
            )

            let chunks = try await persistedChunks(on: storage)
            #expect(chunks.count >= 2, "fixture must produce at least two chunks; got \(chunks.count)")
            expectFixedPhysical(chunks, context: "single ingest")
        }
    }

    /// Two Corpus instances over ONE storage object ingest eight distinct documents
    /// at the same caller instant: two through `ingest`, one per instance, then
    /// four through `ingestBatch`, two per instance, and two through the SQLite
    /// sharded `ingestBatchImport` path over that same estate.
    ///
    /// Every persisted chunk must carry the caller's instant (assertion a), and no
    /// two may share a packed HLC (assertion b). The shared estate generator
    /// sequences stamps across both actors. The documents have distinct text and source IDs, so
    /// every chunk has its own content-addressed id and none is an idempotent no-op.
    @Test func twoCorporaOnOneEstateNeverMintEqualChunkStamps() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try await runBlockingTestWork { try makeScratchStorage() }
            let first = try await Corpus(storage: storage)
            let second = try await Corpus(storage: storage)

            let singles: [(sourceID: String, text: String)] = [
                ("clock-single-1", "Alpha document about caching strategies."),
                ("clock-single-2", "Beta document about concurrency and actors.")
            ]
            for (index, document) in singles.enumerated() {
                let corpus = index.isMultiple(of: 2) ? first : second
                try await corpus.ingest(document.text, sourceID: document.sourceID, now: clockFixedInstant)
            }

            try await first.ingestBatch([
                (text: "Eta document about write ahead logs.", sourceID: "clock-batch-7", now: clockFixedInstant),
                (text: "Theta document about encoder pairs.", sourceID: "clock-batch-8", now: clockFixedInstant)
            ])
            try await second.ingestBatch([
                (text: "Iota document about sparse postings.", sourceID: "clock-batch-9", now: clockFixedInstant),
                (text: "Kappa document about recall fusion.", sourceID: "clock-batch-10", now: clockFixedInstant)
            ])

            try await second.ingestBatchImport([
                (text: "Lambda import about durable journals.", sourceID: "clock-import-11", now: clockFixedInstant),
                (text: "Mu import about deterministic stamps.", sourceID: "clock-import-12", now: clockFixedInstant)
            ])

            let chunks = try await persistedChunks(on: storage)
            #expect(chunks.count == 8, "each document is one chunk; got \(chunks.count) persisted chunks")
            expectFixedPhysical(chunks, context: "two instances")
            expectDistinctPacked(chunks, context: "two instances")
        }
    }

    /// G3: rows past 2^40 ms (the 40-bit packed field wraps there, about 2004-11)
    /// and at 1,760,000,000,000 ms (2025-10) are stored at full width. A new storage
    /// instance on the same file seeds from the greatest stored (physical, logical),
    /// so a stamp at 883,612,800,000 ms (1998) continues after the 2025 row: its
    /// physical time stays at the 2025 instant, with logical count 1. The expected
    /// stamp is written out in full, not read back, so the assertion does not depend
    /// on how the stored rows decode.
    @Test func sqliteReopenContinuesAfterRowsPastThePhysicalBoundary() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let boundary: Int64 = (1 << 40) + 5
            let presentDay: Int64 = 1_760_000_000_000
            let year1998: Int64 = 883_612_800_000
            let configuration = reopenableSQLiteEstate()
            do {
                let storage = try SQLiteStorage(configuration: configuration)
                let corpus = try await Corpus(storage: storage)
                // The earlier instant goes first: one clock never runs backwards, so the
                // row past the boundary is stamped at its own instant only if it comes first.
                try await corpus.ingest("Document past the physical boundary.", sourceID: "boundary-row",
                                        now: epochInstant(boundary))
                try await corpus.ingest("Present day document.", sourceID: "present-row",
                                        now: epochInstant(presentDay))
            }

            // A new storage instance on the same file: the clock reseeds from the stored rows.
            let storage = try SQLiteStorage(configuration: configuration)
            let corpus = try await Corpus(storage: storage)
            try await corpus.ingest("Document dated 1998.", sourceID: "dated-1998", now: epochInstant(year1998))
            let rows = try await persistedChunks(on: storage)
            let observed = describe(rows)
            let fresh = try #require(rows.first { $0.sourceID == "dated-1998" }).hlc
            #expect(fresh == HLC(physicalTime: presentDay, logicalCount: 1, nodeID: 1), "\(observed)")
            let stored = [
                HLC(physicalTime: boundary, logicalCount: 0, nodeID: 1),
                HLC(physicalTime: presentDay, logicalCount: 0, nodeID: 1)
            ]
            for row in stored {
                #expect(fresh > row, "stamp \(fresh) does not continue after the stored \(row)")
            }
            #expect(fresh.physicalTime <= max(presentDay, year1998), "stamp \(fresh) runs past the instant and the latest stored row")
        }
    }

    /// The everyday reseed: a present-day instant, the first storage instance
    /// released, a new instance on the same file, a second document at the same
    /// instant. The second stamp follows the persisted one.
    @Test func sqliteReopenAtPresentDayInstantKeepsStampsDistinct() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let presentDay: Int64 = 1_760_000_000_000
            let instant = epochInstant(presentDay)
            let configuration = reopenableSQLiteEstate()
            do {
                let storage = try SQLiteStorage(configuration: configuration)
                let corpus = try await Corpus(storage: storage)
                try await corpus.ingest("Present day document one.", sourceID: "present-a", now: instant)
            }

            let storage = try SQLiteStorage(configuration: configuration)
            let corpus = try await Corpus(storage: storage)
            try await corpus.ingest("Present day document two, reopened.", sourceID: "present-b", now: instant)
            let rows = try await persistedChunks(on: storage)
            let observed = describe(rows)
            #expect(rows.count == 2, "\(observed)")
            #expect(Set(rows.map { $0.hlc.packed }).count == 2, "\(observed)")
            // The full-width physical time is the instant itself, not its low 40 bits.
            #expect(rows.first { $0.sourceID == "present-a" }?.hlc == HLC(physicalTime: presentDay, logicalCount: 0, nodeID: 1), "\(observed)")
            #expect(rows.first { $0.sourceID == "present-b" }?.hlc == HLC(physicalTime: presentDay, logicalCount: 1, nodeID: 1), "\(observed)")
        }
    }

    /// A Corpus is released, then a new Corpus is opened over the same storage
    /// object and ingests at the same caller instant. Every persisted chunk must
    /// carry that instant (assertion a), and no two may share a packed HLC
    /// (assertion b).
    ///
    /// The first instance ingests two documents, so its generator has advanced by
    /// the time the second starts. A fresh generator that starts from zero stamps
    /// the caller's physical time with logical count 0 again. That equal stamp is
    /// what assertion (b) catches once the physical time is the caller's instant.
    @Test func reopenedCorpusOnSameEstateContinuesTheSequence() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            do {
                let first = try await Corpus(storage: storage)
                try await first.ingest(
                    "Reopen session one stores this sentence.",
                    sourceID: "reopen-first",
                    now: clockFixedInstant
                )
                try await first.ingest(
                    "Reopen session one stores a second sentence.",
                    sourceID: "reopen-first-2",
                    now: clockFixedInstant
                )
            }

            // `first` is out of scope. The next instance shares only the storage object.
            let second = try await Corpus(storage: storage)
            try await second.ingest(
                "Reopen session two stores this sentence.",
                sourceID: "reopen-second",
                now: clockFixedInstant
            )

            let chunks = try await persistedChunks(on: storage)
            #expect(chunks.count == 3, "three documents are three chunks; got \(chunks.count) persisted chunks")
            expectFixedPhysical(chunks, context: "reopened instance")
            expectDistinctPacked(chunks, context: "reopened instance")
        }
    }
}
