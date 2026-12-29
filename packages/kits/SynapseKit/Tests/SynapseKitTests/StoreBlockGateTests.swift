// StoreBlockGateTests.swift
//
// VectorStore's multi-row writes run in a `storage.transaction { }` block.
// While
// such a block is open, a write from another task waits for it to end
// instead of joining it; when the block fails and rolls back, the other
// task's write survives (PERSISTENCEKIT_SPEC B-2a).
//
// The block is held open at its first write to `vectors` by a `WriteHold`
// (PersistenceKitTestSupport), which then fails that write so the block rolls
// back. The foreign write goes to a probe table on the same SQLite storage.
// A write that joined the block would finish while it is open and vanish
// with its rollback.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

@Suite("StoreBlockGateTests", .serialized, .timeLimit(.minutes(1)), .scratchDirectory)
struct StoreBlockGateTests {

    private static let probeSchema = SchemaDeclaration(
        kitID: "StoreBlockGateProbe", version: 1,
        tables: [TableDeclaration(name: "probe_items",
            columns: [.uuid("id"), .text("val", nullable: true)], primaryKey: ["id"])])

    private let now = Date(timeIntervalSince1970: 1_757_000_000)

    /// Run `call` (a VectorStore write whose block writes `vectors`) with the
    /// block held open and then failed; meanwhile insert a probe row from
    /// another task. Returns whether the probe write finished while the block
    /// was open, and whether it survived the rollback.
    private func runHeld(
        _ call: @escaping @Sendable (VectorStore) async throws -> Void
    ) async throws -> (finishedInsideBlock: Bool, survived: Bool, vectorRows: Int) {
        let base = try makeScratchStorage()
        try await base.open(schema: VectorStore.schemaDeclaration)
        try await base.open(schema: Self.probeSchema)
        let hold = WriteHold(table: "vectors", failAfterRelease: true)
        let held = FaultingStorage(wrapping: base, cell: FaultCell(table: "none"), hold: hold)
        let store = VectorStore(storage: held)
        let blockTask = Task { try await call(store) }
        await hold.waitUntilReached()

        let probeID = UUID()
        let probe = Task {
            _ = try await base.rowStore.insert(table: "probe_items",
                values: ["id": .uuid(probeID), "val": .text("foreign")])
        }
        // A write that joined the block finishes at once; a held one cannot
        // finish until the block ends. Half a second is ample for the former.
        var finishedInside = false
        let clock = ContinuousClock()
        let deadline = clock.now.advanced(by: .milliseconds(500))
        while clock.now < deadline {
            if try await base.rowStore.count(table: "probe_items", where: nil) > 0 {
                finishedInside = true
                break
            }
            try await Task.sleep(for: .milliseconds(10))
        }
        await hold.release()
        await #expect(throws: WriteHold.Failure.self) { try await blockTask.value }
        try await probe.value
        let survived = try await base.rowStore.count(table: "probe_items", where: nil) == 1
        let vectorRows = try await base.rowStore.count(table: "vectors", where: nil)
        return (finishedInside, survived, vectorRows)
    }

    @Test("VectorStore.replaceModelVectors: a foreign write waits for the block and survives its rollback")
    func replaceModelVectorsBlockIsGated() async throws {
        let input = VectorPayloadInput(itemID: "item-a", vectorIndex: 0,
            payload: VectorPayload(floats: [0.1, 0.2, 0.3]),
            modelID: "model-a", modelVersion: "1.0.0", filedAt: now)
        let outcome = try await runHeld { store in
            try await store.replaceModelVectors(modelID: "model-a", [input])
        }
        #expect(!outcome.finishedInsideBlock, "the foreign write ran inside the open block")
        #expect(outcome.survived, "the foreign write must survive the block's rollback")
        #expect(outcome.vectorRows == 0, "the failed block's vector rows must roll back")
    }

    @Test("VectorStore.writeSpanVectors: a foreign write waits for the block and survives its rollback")
    func writeSpanVectorsBlockIsGated() async throws {
        let spans = [SpanVectorInput(index: 0, int8: [1, -1, 2, -2], scale: 0.5,
                                     startWord: 0, endWord: 60, contentVersion: "cv-0")]
        let now = self.now
        let outcome = try await runHeld { store in
            try await store.writeSpanVectors(itemID: "item-a", modelID: "minilm-l6-v2-w60",
                                             modelVersion: "r1", spans: spans, filedAt: now)
        }
        #expect(!outcome.finishedInsideBlock, "the foreign write ran inside the open block")
        #expect(outcome.survived, "the foreign write must survive the block's rollback")
        #expect(outcome.vectorRows == 0, "the failed block's span rows must roll back")
    }
}
