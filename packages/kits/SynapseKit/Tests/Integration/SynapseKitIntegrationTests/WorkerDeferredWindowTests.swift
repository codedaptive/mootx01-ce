// WorkerDeferredWindowTests.swift
//
// A commit worker scheduled before a deferred-index window opens must wait for
// the window's publication instead of installing inside it.
//
// Integration group (decision 281, global rule 11): the case parks the real
// publication worker on an entry hold, opens the window while it is parked and
// releases it, so it runs on holds, latches and a background worker over a
// storage composition (InMemory under a forwarding, reference-type wrapper), not a
// unit in isolation. Its fixtures (`TapStorage`, the latches and holds, `Fixture`,
// `engramFor`): SynapseKitIntegrationTestSupport.swift (`Fixture`) and its
// +TapStorage, +Synchronisation and +ShadowHelpers files. Rust twin (R-14):
// rust/tests/integration/worker_deferred_window_tests/.

import Testing
import Foundation
import EngramLib
import PersistenceKit
@testable import SynapseKit

@Suite("Worker deferred window: a scheduled commit worker and a deferred-index window",
       .serialized, .timeLimit(.minutes(1)))
struct WorkerDeferredWindowTests {

    @Test("a worker scheduled before a deferred window waits for publication")
    func workerScheduledBeforeDeferredWindowWaitsForPublish() async throws {
        let tap = try await openTap(.inMemory)
        let store = VectorStore(storage: tap)
        try await store.withShadowMutationTransaction { _ in }
        _ = try await store.findNearest(probe: engramFor(701), modelID: Fixture.other, limit: 1)

        let entry = Hold()
        defer { entry.release() }
        let admitted = Latch()
        let installedForeign = Cell(false)
        await store._setResidentNotificationInstallProbe { changes in
            if changes.contains(where: { $0.values?["item_id"] == .text("foreign") }) {
                installedForeign.value = true
            }
        }
        await store._setCommitWorkerEntryHoldForTesting { await entry.arrive() }
        await store._setCommitWorkerAdmissionProbeForTesting { _ in admitted.open() }
        let payload = VectorPayload(engram: engramFor(701))
        try await tap.transaction { txn in
            try await txn.rowStore.upsert(
                table: "vectors",
                values: ["id": .uuid(UUID()), "item_id": .text("foreign"), "vector_index": .int(0),
                         "model_id": .text(Fixture.other), "model_version": .text("1"),
                         "kind": .int(Int64(payload.kind.rawValue)), "dim": .int(Int64(payload.dim)),
                         "payload": .blob(Data(payload.bytes)), "scale": .null,
                         "filed_at": .timestamp(Fixture.now), "generation": .int(0)],
                conflictColumns: ["item_id", "vector_index", "model_id", "generation"])
        }
        await entry.reached.wait()
        try await store.beginDeferredIndex()
        entry.release()
        await admitted.wait()

        let work = await store._residentNotificationWorkForTesting()
        #expect(work.queued > 0)
        #expect(work.scheduled == false)
        #expect(!installedForeign.value)
        #expect(await store._publicationFailureForTesting() == nil)

        try await store.publishResidentIndex()
        #expect(installedForeign.value)
        let hits = try await store.findNearest(probe: engramFor(701), modelID: Fixture.other, limit: 1)
        #expect(hits.first?.itemID == "foreign")
        #expect(await store._residentNotificationWorkForTesting().queued == 0)
        #expect(await store._publicationFailureForTesting() == nil)
    }
}
