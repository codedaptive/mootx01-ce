// RecordFiledDateTests.swift
//
// Gates G1-G7 of ruling S-202 (CORPUSKIT 6.0.0, corpus-enqueue-filedat-s194).
//
// Rule under test. Every vector the content engine writes is filed at its
// record's filed date (`vectors.filed_at`), taken from the record being
// embedded. The write instant of a reindex, retrain, drain or recency read
// never becomes a vector's filed date. The enqueue instant feeds only the
// queue stamp (`submittedAt`). Timestamps about the write itself (index-state,
// coverage, counts, checkpoints) keep the write instant.
//
// Instants, in milliseconds since the epoch:
//   fileMillis  = 1_000_000       the record's filed date, the standalone
//                                 document's created_at
//   writeMillis = 9_000_000_000   the instant of the reindex, retrain, drain
//                                 or recency read that re-embeds the record
//
// G6 asserts two things. Its vector-filing assertion is a filed-date gate like
// the others. Its counts `updated_at` assertion is a parity pin: the Swift drain
// already stamps the batch instant there, and the Rust port makes the same
// assertion.

import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SQLite3
import SubstrateTypes
import SynapseKit
import Testing
@testable import CorpusKit

@Suite("Record filed date (S-202)", .scratchDirectory)
struct RecordFiledDateTests {

    /// The first put must report the same capture date as every later read or
    /// re-put, even when SQLite clamps a caller's date at its durable ceiling.
    @Test("Standalone put returns the stored capture date at the timestamp boundary")
    func standalonePutReturnsStoredCaptureDateAtTimestampBoundary() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        try await storage.migrate(to: CorpusDocumentStore.schemaDeclaration)
        let store = CorpusDocumentStore(storage: storage)
        // One millisecond beyond 9999-12-31T23:59:59.999Z; also pin a valid date.
        for (id, capture) in [
            ("beyond-ceiling", FiledInstant.date(253_402_300_800_000)),
            ("valid", FiledInstant.file)
        ] {
            let first = try await store.put("harbour ferry", id: id, now: capture)
            let read = try #require(try await store.record(for: id))
            let identical = try await store.put("harbour ferry", id: id, now: FiledInstant.write)
            let changed = try await store.put("copper lantern", id: id, now: FiledInstant.write)
            let changedRead = try #require(try await store.record(for: id))
            #expect(first.filedAt == read.filedAt)
            #expect(first.filedAt == identical.filedAt)
            #expect(first.filedAt == changed.filedAt)
            #expect(first.filedAt == changedRead.filedAt)
            if id == "valid" {
                #expect(first.filedAt == capture)
            } else {
                #expect(read.filedAt < capture, "SQLite must have clamped the capture date")
            }
            #expect(first.revision == 1)
            #expect(identical.revision == 1)
            #expect(changed.revision == 2)
            #expect(changedRead.text == "copper lantern")
        }
    }

}
