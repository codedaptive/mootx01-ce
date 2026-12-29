// DerivedObserverOrderTests.swift
//
// `DerivationSyncStorage.observer` handles one stream's table changes, drawer
// source events and due retries in arrival order, and finishes each retraction
// scan, every delete it emits included, before it takes the next item. A write
// that arrives while a scan is in flight is therefore delivered after the
// scan's deletes, so a peer never sees a stale delete stamped after it.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

@Suite("DerivationSyncStorage observer finishes a retraction scan before a later write")
struct DerivedObserverOrderTests {
    /// Source access whose first check parks until the test releases it and then
    /// refuses; every later check permits. The park has no time limit of its own,
    /// so the scan goes on only when the test releases it; the test's time limit
    /// bounds it.
    actor AccessGate {
        let parked: AsyncStream<Void>
        private let parkedSignal: AsyncStream<Void>.Continuation
        private var checks = 0
        private var held: CheckedContinuation<Void, Never>?

        init() {
            let (stream, signal) = AsyncStream<Void>.makeStream()
            parked = stream
            parkedSignal = signal
        }

        func check() async -> Bool {
            checks += 1
            guard checks == 1 else { return true }
            await withCheckedContinuation { held = $0; parkedSignal.yield() }
            return false
        }

        func release() { held?.resume(); held = nil }
    }

    /// One event as the stream delivered it.
    struct Observed: Equatable {
        let event: StorageEvent
        let rowKey: String?
    }

    static let drawerID = "8D4F6B5E-A072-4193-8EBD-3F4A5B6C7D8E"
    static let retractedPartID = "9E5A7C6F-B183-42A4-9FCE-4A5B6C7D8E9F"
    static let laterPartID = "AF6B8D7A-C294-43B5-A0DF-5B6C7D8E9FA0"

    /// The `.timeLimit` below is one minute; it bounds a wait that never ends.
    @Test("a scan's retraction is delivered before a write that arrived during the scan",
          .timeLimit(.minutes(1)))
    func scanRetractionPrecedesAWriteDuringTheScan() async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await base.open(schema: SchemaDeclaration(kitID: "observer-order-sources", version: 1, tables: [
            .init(name: "drawers", columns: [.text("id"), .text("content"), .int("adjectiveBitmap")],
                  primaryKey: ["id"]),
        ]))
        try await base.open(schema: DerivationStore.schemaDeclaration)
        _ = try await base.rowStore.insert(table: "drawers", values: ["id": .text(Self.drawerID),
            "content": .text("source body"), "adjectiveBitmap": .int(0)])
        let result = try DerivationResult(workKey: WorkKey(sourceRevision: SourceRevision(estateID: "estate",
                sourceID: Self.drawerID, contentDigest: DerivationIdentity.contentDigest("source body"),
                contextRevision: "kind:0"),
            taskID: "fact-extraction", semanticRecipeID: "recipe", catalogID: "catalog", targetPolicyRevision: "1"),
            producerDeviceID: "device", packageID: "package", providerRecipeID: "provider",
            qualityProfileID: "quality", outcome: .completeEmpty,
            coverage: DerivationCoverage(requestedShapeIDs: ["shape"], coveredRangesByShape: [:], complete: true),
            artifactRefs: [], createdAt: 1)
        try await DerivationStore(storage: base).stage(result)
        let part: @Sendable (String, Int64) -> [String: TypedValue] = { id, index in
            ["id": .text(id), "result_id": .text(result.resultID), "artifact_id": .text("facts-v1"),
             "part_index": .int(index), "digest": .text("digest"), "payload": .blob(Data([1]))]
        }
        _ = try await base.rowStore.insert(table: "derivation_result_parts", values: part(Self.retractedPartID, 0))

        let gate = AccessGate()
        let storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in await gate.check() })
        var events = storage.observer.observe(table: "derivation_result_parts",
            events: [.insert, .update, .delete]).makeAsyncIterator()
        var parked = gate.parked.makeAsyncIterator()
        // A local drawer edit starts the source's retraction scan, which parks in its access check.
        _ = try await base.rowStore.update(table: "drawers", values: ["content": .text("edited body")],
            where: .eq(Column(table: "drawers", name: "id"), .text(Self.drawerID)))
        // `parked` is never finished, so `next()` returns nil only when the test's task is
        // cancelled; the `#require` then stops the test.
        _ = try #require(await parked.next())
        do {
            _ = try await base.rowStore.insert(table: "derivation_result_parts", values: part(Self.laterPartID, 1))
        } catch {
            // Release the parked scan before failing, so its continuation is not left waiting.
            await gate.release()
            throw error
        }
        await gate.release()

        let first = try #require(await events.next())
        let second = try #require(await events.next())
        #expect([first, second].map { Observed(event: $0.event, rowKey: $0.rowKey?.uuidString) } == [
            Observed(event: .delete, rowKey: Self.retractedPartID),
            Observed(event: .insert, rowKey: Self.laterPartID),
        ])
    }
}
