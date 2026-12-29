// Corpus.ingestBatch's windows write through the block's own handle
// (PERSISTENCEKIT_SPEC B-2a): the chunk window's removed-source clear, bundle
// insert, Merkle rollup and BM25 index, and the vector window's addPayloads.
// Their rows are therefore in the window's transaction on every backend,
// PostgreSQL included. `BlockHandleOnlyStorage` refuses a write made through
// the storage's outer handles while a block is open, so a window that still
// wrote through `storage.rowStore` fails here.
//
// The wrapper is not a `SQLiteStorage`, so ingest takes the serial path
// (`writeChunkWindow` and the serial vector window). The SQLite parallel
// import window calls the same `into:` writers.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@testable import CorpusKit

@Suite("IngestBlockHandleTests", .serialized, .timeLimit(.minutes(2)), .scratchDirectory)
struct IngestBlockHandleTests {

    private static let fixedNow = Date(timeIntervalSinceReferenceDate: 1_000_000)

    /// SPEC § 2.40.0; Rust twin `ingest_batch_import_windows_use_the_block_handle`.
    @Test func ingestBatchImportWindowsUseTheBlockHandle() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let base = try await runBlockingTestWork { try makeScratchStorage() }
            let corpus = try await Corpus(storage: BlockHandleOnlyStorage(wrapping: base))
            try await corpus.ingestBatchImport([
                (text: "Cryptography secures communication using mathematical algorithms and keys.",
                 sourceID: "source-crypto", now: Self.fixedNow),
                (text: "Machine learning trains neural networks on data without explicit rules.",
                 sourceID: "source-ml", now: Self.fixedNow),
            ])
            #expect(try await base.rowStore.count(table: "chunks", where: nil) > 0)
            #expect(try await base.rowStore.count(table: "corpus_metadata", where: nil) == 2)
        }
    }

    @Test("every ingest window writes through the block's handle")
    func ingestWindowsUseTheBlockHandle() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let base = try await runBlockingTestWork { try makeScratchStorage() }
            let corpus = try await Corpus(storage: BlockHandleOnlyStorage(wrapping: base))
            try await corpus.ingestBatch([
                (text: "Cryptography secures communication using mathematical algorithms and keys.",
                 sourceID: "source-crypto", now: Self.fixedNow),
                (text: "Machine learning trains neural networks on data without explicit rules.",
                 sourceID: "source-ml", now: Self.fixedNow),
            ])
            #expect(try await base.rowStore.count(table: "chunks", where: nil) > 0)
            #expect(try await base.rowStore.count(table: "corpus_metadata", where: nil) == 2)
            #expect(try await base.rowStore.count(table: "iix_doclens", where: nil) > 0)
            #expect(try await base.rowStore.count(table: "vectors", where: nil) > 0)
        }
    }
}
