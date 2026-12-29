// BulkReembedTests.swift
//
// The whole-estate re-embed (`reindex`) is a bulk pass: ids walk in large
// chunks, each chunk is embedded in parallel and written as ONE transaction,
// automatic WAL checkpoints are suspended, and one checkpoint ends the pass.
//
//   b1. Chunk size changes nothing but the commit count: vectors, coverage and
//       checkpoints written with 1-record chunks equal those written with one
//       chunk.
//   b2. A pass over N records commits ceil(N / chunk) transactions that write
//       re-embed tables and runs exactly one end-of-pass checkpoint.
//   b3. A pass interrupted mid-way leaves the records it had not finished
//       with checkpoint and coverage from the earlier pass, and the next pass completes.

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import CorpusKitProviders
@testable import CorpusKit
import CorpusKitTestSupport

@Suite("Bulk re-embed", .serialized, .scratchDirectory)
struct BulkReembedTests {

    @Test("b1 chunk size changes the commit count, not the rows")
    func chunkSizeDoesNotChangeTheRows() async throws {
        var results: [[String]] = []
        for chunk in [1, 2, 20_000] {
            let storage = try await runBlockingTestWork { try makeScratchStorage() }
            let source = BulkSource()
            // Three records cross the 2-record chunk boundary with one trailing record.
            await fill(source, count: 3)
            let engine = try await makeEngine(storage: storage, source: source)
            await engine.setReembedChunkSize(chunk)
            // Every reindex retrains from scratch (a forced train) before the
            // chunked re-embed, so one pass on a fresh estate is the
            // retrain-then-re-embed pass.
            try await engine.reindex(now: Self.now)
            results.append(try await derivedRows(storage))
        }
        #expect(!results[0].isEmpty)
        #expect(results[0] == results[1], "2-record chunks write what 1-record chunks write")
        #expect(results[0] == results[2], "one chunk writes what 1-record chunks write")
    }

    @Test("b2 N records commit ceil(N / chunk) chunk transactions and one checkpoint")
    func commitsPerChunkAndOneCheckpoint() async throws {
        let sqlite = try await runBlockingTestWork { try makeScratchSQLiteStorage() }
        let counter = ReembedTransactionCounter()
        let storage = CountingStorage(inner: sqlite, counter: counter)
        let source = BulkSource()
        await fill(source, count: 6)
        let engine = try await makeEngine(storage: storage, source: source)

        // The training a reindex runs first writes only basis, counts and
        // reference rows, none of which the counter counts, so the first pass
        // on a fresh estate counts its re-embed commits alone.
        _ = counter.take()
        await engine.setReembedChunkSize(6)
        let checkpointsBefore = await sqlite.bulkWriteCheckpointCount()
        try await engine.reindex(now: Self.now)
        let oneChunk = counter.take()
        #expect(await sqlite.bulkWriteCheckpointCount() - checkpointsBefore == 1)

        await engine.setReembedChunkSize(2)
        try await engine.reindex(now: Self.now)
        let threeChunks = counter.take()
        #expect(await sqlite.bulkWriteCheckpointCount() - checkpointsBefore == 2,
                "still exactly one checkpoint per pass")
        #expect(oneChunk == 1)
        #expect(threeChunks == 3)
        #expect(threeChunks - oneChunk == 2, "6 records in chunks of 2 add two commits over one chunk of 6")
    }

    @Test("b3 an interrupted pass keeps old checkpoints for unfinished records and resumes")
    func interruptedPassResumes() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let source = BulkSource()
        await fill(source, count: 6)
        let engine = try await makeEngine(storage: storage, source: source)
        await engine.setReembedChunkSize(2)
        let first = Date(timeIntervalSinceReferenceDate: 23_000_000)
        let second = Date(timeIntervalSinceReferenceDate: 23_100_000)
        let third = Date(timeIntervalSinceReferenceDate: 23_200_000)
        try await engine.reindex(now: first)
        #expect(Set(try await checkpointStamps(storage).values).count == 1)

        // Count the batched reads one full pass makes (the retrain's reads,
        // then one read per chunk of 2: three chunks), then fail from the
        // second chunk's read on: the first chunk finishes, the rest do not.
        let readsBefore = await source.batchReads
        try await engine.reindex(now: second)
        let readsPerPass = await source.batchReads - readsBefore
        let passTwo = try await checkpointStamps(storage)
        let passTwoCoverage = try await coverageStamps(storage)
        #expect(Set(passTwo.values).count == 1, "a clean pass stamps every record")

        await source.failBatchReadsAfter(readsPerPass - 2)
        await #expect(throws: BulkSource.SourceFault.self) {
            try await engine.reindex(now: third)
        }
        await source.failBatchReadsAfter(nil)
        let mid = try await checkpointStamps(storage)
        let rewritten = mid.filter { passTwo[$0.key] != $0.value }.count
        #expect(rewritten == 2, "only the finished chunk was rewritten")
        #expect(mid.count - rewritten == 4, "unfinished records keep their old checkpoint")
        // Coverage commits in the chunk's transaction with its checkpoints, so
        // it shows the same split.
        let midCoverage = try await coverageStamps(storage)
        #expect(midCoverage.filter { $0.value != passTwoCoverage[$0.key] }.count == 2)

        try await engine.reindex(now: third)
        let final = try await checkpointStamps(storage)
        #expect(final.count == 6)
        #expect(Set(final.values).count == 1, "the resumed pass rewrote every record")
        #expect(final.values.first != passTwo.values.first)
    }
}
