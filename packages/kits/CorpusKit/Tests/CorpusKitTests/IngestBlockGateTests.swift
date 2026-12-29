// Corpus.ingestBatch commits each window in a `storage.transaction { }`
// block: the chunk window (removed-source clear, bundle insert, BM25 index)
// and the vector window (addPayloads). While such a block is open, a write from
// another task waits for it to end instead of joining it; when the block
// fails and rolls back, the other task's write survives (PERSISTENCEKIT_SPEC
// B-2a).
//
// A `WriteHold` (PersistenceKitTestSupport) parks the block's first write to
// a chosen table and then fails it. The foreign write goes to a probe table
// on the same SQLite storage. A write that joined the block would finish
// while it is open and vanish with its rollback.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@testable import CorpusKit

@Suite("IngestBlockGateTests", .serialized, .timeLimit(.minutes(2)), .scratchDirectory)
struct IngestBlockGateTests {

    private static let probeSchema = SchemaDeclaration(
        kitID: "IngestBlockGateProbe", version: 1,
        tables: [TableDeclaration(name: "probe_items",
            columns: [.uuid("id"), .text("val", nullable: true)], primaryKey: ["id"])])

    private static let fixedNow = Date(timeIntervalSinceReferenceDate: 1_000_000)

    private struct Outcome {
        let finishedInsideBlock: Bool
        let survived: Bool
        let chunkRows: Int
        let vectorRows: Int
    }

    /// Ingest two documents with the block that first writes `heldTable` held
    /// open and then failed; meanwhile insert a probe row from another task.
    private func ingestHeld(at heldTable: String) async throws -> Outcome {
        let base = try await runBlockingTestWork { try makeScratchStorage() }
        try await base.open(schema: Self.probeSchema)
        let hold = WriteHold(table: heldTable, failAfterRelease: true)
        let held = FaultingStorage(wrapping: base, cell: FaultCell(table: "none"), hold: hold)
        let corpus = try await Corpus(storage: held)
        let ingest = Task {
            try await corpus.ingestBatch([
                (text: "Cryptography secures communication using mathematical algorithms and keys.",
                 sourceID: "source-crypto", now: Self.fixedNow),
                (text: "Machine learning trains neural networks on data without explicit rules.",
                 sourceID: "source-ml", now: Self.fixedNow),
            ])
        }
        await hold.waitUntilReached()

        let completed = AsyncStream<Void>.makeStream(bufferingPolicy: .bufferingNewest(1))
        let probe = Task {
            _ = try await base.rowStore.insert(table: "probe_items",
                values: ["id": .uuid(UUID()), "val": .text("foreign")])
            completed.continuation.yield(())
        }
        // Observe completion while the block is held. Keep the 500 ms negative
        // observation window, but await the signal rather than poll SQLite.
        let finishedInside = try await withThrowingTaskGroup(of: Bool.self) { group in
            group.addTask {
                for await _ in completed.stream { return true }
                return false
            }
            group.addTask {
                try await Task.sleep(for: .milliseconds(500))
                return false
            }
            defer { group.cancelAll() }
            return try await group.next() ?? false
        }
        await hold.release()
        await #expect(throws: WriteHold.Failure.self) { try await ingest.value }
        try await probe.value
        return Outcome(
            finishedInsideBlock: finishedInside,
            survived: try await base.rowStore.count(table: "probe_items", where: nil) == 1,
            chunkRows: try await base.rowStore.count(table: "chunks", where: nil),
            vectorRows: try await base.rowStore.count(table: "vectors", where: nil))
    }

    @Test("chunk window: a foreign write waits for the block and survives its rollback")
    func chunkWindowBlockIsGated() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let outcome = try await ingestHeld(at: "removed_sources")
            #expect(!outcome.finishedInsideBlock, "the foreign write ran inside the open chunk window")
            #expect(outcome.survived, "the foreign write must survive the window's rollback")
            #expect(outcome.chunkRows == 0, "the failed window's chunks must roll back")
        }
    }

    @Test("vector window: a foreign write waits for the block and survives its rollback")
    func vectorWindowBlockIsGated() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let outcome = try await ingestHeld(at: "vectors")
            #expect(!outcome.finishedInsideBlock, "the foreign write ran inside the open vector window")
            #expect(outcome.survived, "the foreign write must survive the window's rollback")
            #expect(outcome.chunkRows > 0, "the committed chunk window must remain")
            #expect(outcome.vectorRows == 0, "the failed vector window's rows must roll back")
        }
    }
}
