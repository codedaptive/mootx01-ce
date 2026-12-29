// ShadowMutationTransactionIntegrationTests.swift
//
// The shadow mutation transaction (SYNAPSEKIT 5.3.0) beside the store's real
// commit worker: two roots. idleSubscribedWorkerNeverRefusesBoundary: an idle
// worker never refuses a shadow mutation boundary, and still installs a foreign
// commit made after it. workerRefusedDuringBoundaryResumesAfter: a committed
// change the worker could not install during a boundary is installed after it,
// and the refused worker makes no row call.
//
// Integration group (decision 281, global rule 11): both wait on a clock and a
// background worker, not a unit in isolation. The idle case sleeps 300 ms
// (`Task.sleep(for: .milliseconds(300))`) for the worker to stay idle and polls
// every 10 ms for the install; the refused case holds the real worker at entry
// (`Hold`) and waits on it through `Latch` opens (`hold.reached.wait()` :124,
// `probed.wait()` :128, `installed.wait()` :138), then calls `settle(store)`
// (:139), a 30-second deadline poll (`waitUntil`). The other cases stay in the unit suite
// (Tests/SynapseKitTests/ShadowMutationTransactionTests.swift).
// Fixtures (`TapStorage`, `Fixture`, `Cell`, `Latch`, `Hold`, `settle`, `caught`):
// SynapseKitIntegrationTestSupport.swift (`Fixture`) and its +TapStorage,
// +Synchronisation and +ShadowHelpers files; `RowTap`: RowTap.swift. Rust twins
// (R-14), idle_subscribed_worker_never_refuses_boundary and
// worker_refused_during_boundary_resumes_after:
// rust/tests/integration/shadow_mutation_worker_tests.rs.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
@testable import SynapseKit

@Suite("Shadow mutation transaction integration: the commit worker around a boundary",
       .serialized, .scratchDirectory, .timeLimit(.minutes(1)))
struct ShadowMutationTransactionIntegrationTests {

    @Test("an idle subscribed worker never refuses a shadow mutation boundary and still installs later work",
          arguments: ShadowMutationBackend.allCases)
    func idleSubscribedWorkerNeverRefusesBoundary(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        try await store.addPayloads([binaryInput("seed-bin", Fixture.other, seed: 700)])
        _ = try await store.findNearest(probe: engramFor(700), modelID: Fixture.other, limit: 1)
        try await store.withShadowMutationTransaction { _ in }
        #expect(await settle(store))

        let admissions = Mutex(0)
        let entries = Mutex(0)
        await store._setCommitWorkerAdmissionProbeForTesting { _ in admissions.withLock { $0 += 1 } }
        await store._setCommitWorkerEntryHoldForTesting { entries.withLock { $0 += 1 } }
        try await Task.sleep(for: .milliseconds(300))

        let boundaryError = await caught { try await store.withShadowMutationTransaction { _ in } }
        #expect(boundaryError == nil)
        #expect(admissions.withLock { $0 } == 0)
        #expect(entries.withLock { $0 } == 0)
        #expect(await store._residentNotificationWorkForTesting().scheduled == false)
        await store._setCommitWorkerAdmissionProbeForTesting(nil)
        await store._setCommitWorkerEntryHoldForTesting(nil)

        let installed = Cell(false)
        await store._setResidentNotificationInstallProbe { changes in
            if changes.contains(where: { $0.values?["item_id"] == .text("foreign") }) {
                installed.value = true
            }
        }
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
        let clock = ContinuousClock()
        let deadline = clock.now.advanced(by: .seconds(2))
        while !installed.value && clock.now < deadline {
            try await Task.sleep(for: .milliseconds(10))
        }
        #expect(installed.value)
        #expect(await settle(store))
        let hits = try await store.findNearest(probe: engramFor(701), modelID: Fixture.other, limit: 1)
        #expect(hits.first?.itemID == "foreign")
    }

    @Test("a committed change the worker could not install during the boundary is installed after it",
          arguments: ShadowMutationBackend.allCases)
    func workerRefusedDuringBoundaryResumesAfter(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        try await store.addPayloads([binaryInput("seed-bin", Fixture.other, seed: 700)])
        _ = try await store.findNearest(probe: engramFor(700), modelID: Fixture.other, limit: 1)
        try await store.withShadowMutationTransaction { _ in }
        #expect(await settle(store))
        let hold = Hold()
        let probed = Latch()
        let admitted = Cell<Bool?>(nil)
        let installedForeign = Cell(false)
        let installed = Latch()
        await store._setResidentNotificationInstallProbe { changes in
            if changes.contains(where: { $0.values?["item_id"] == .text("foreign") }) {
                installedForeign.value = true
                installed.open()
            }
        }
        await store._setCommitWorkerEntryHoldForTesting { await hold.arrive() }
        await store._setCommitWorkerAdmissionProbeForTesting { result in
            admitted.value = result
            probed.open()
        }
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
        await hold.reached.wait()
        try await store.withShadowMutationTransaction { _ in
            let callsBefore = tap.tap.count
            hold.release()
            await probed.wait()
            #expect(admitted.value == false)
            #expect(!installedForeign.value)
            #expect(await store._publicationFailureForTesting() == nil)
            #expect(tap.tap.count == callsBefore, "a refused worker does not attempt publication")
            let work = await store._residentNotificationWorkForTesting()
            #expect(work.queued > 0)
        }
        await store._setCommitWorkerEntryHoldForTesting(nil)
        await store._setCommitWorkerAdmissionProbeForTesting(nil)
        await installed.wait()
        #expect(await settle(store))
        let hits = try await store.findNearest(probe: engramFor(701), modelID: Fixture.other, limit: 1)
        #expect(hits.first?.itemID == "foreign")
    }
}
