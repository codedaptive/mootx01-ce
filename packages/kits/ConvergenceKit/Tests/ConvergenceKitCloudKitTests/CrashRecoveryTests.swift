@testable import ConvergenceKitCloudKitTestSupport
// CrashRecoveryTests.swift
//
// Crash and kill recovery scenarios.
//
// "Simulated death" pattern: engine.disable() tears down observer tasks and
// clears in-memory state. A fresh CloudKitSyncEngine is created and enable()d
// on the SAME Storage instance, which keeps its in-memory tables alive (outbox,
// sync-meta, change token, device identity). This models process death and restart
// for an InMemoryStorage backend — see TwoEstateFixture.restartEngine(_:storage:).
//
// Scenarios:
//   (1) Die after local write, before drain: the outbox survives, drains on restart,
//       and the peer converges.
//   (2) Die mid-push (transport accepted, outbox not confirmed): re-push is idempotent,
//       with no duplicate divergence. The re-pushed record carries the .uuid type tag.
//   (3) Die after pull applied, before token persisted: re-pull is idempotent under
//       every conflict policy (LWW tested).
//   (4) Die during slot heartbeat: fence verification on restart is correct, and push
//       recovers after re-enable.
//   (5) FaultInjector partial batch failure: failed entries keep an incremented
//       retry_count, are retried on the next push, and converge. Parked entries stay
//       parked across restart.
//   (4) and (5) are in CrashRecoveryTests+HeartbeatAndPartialBatch.swift.
//
// Waits check their condition every few milliseconds (waitUntil, writeLocal) and
// end as soon as it holds; no assertion depends on a fixed delay. Each fixture
// detaches its automatic outbox-drain pushes, so only the pushes and pulls a
// scenario issues reach the cloud, however slowly the test runs.
// Determinism is guaranteed by fresh InMemoryStorage + CloudZoneFake per test.

import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit

// MARK: - Suite

@Suite("CVK-ICLOUD P4-M2 — Crash/kill recovery")
struct CrashRecoveryTests {

    // MARK: - (1) Die after local write, before drain

    /// Estate A writes a row and then dies before the outbox is drained.
    /// After restart the outbox entry survives (durable side table) and is
    /// drained on the next push cycle. Estate B then pulls and receives the row.
    ///
    /// This tests that the outbox survives engine disable/enable, because enable() calls
    /// drainLeftovers() and logs any pending entries.
    @Test("(1) outbox survives crash before drain — drains on restart, peer converges")
    func outboxSurvivesCrashBeforeDrain() async throws {
        let fixture = try await TwoEstateFixture.make()
        await fixture.detachAutomaticPush()
        let rowID = UUID()

        // Write on A (outbox entry created).
        try await fixture.writeA(row: ["id": .uuid(rowID), "title": .text("survive-crash"), "value": .int(1)])

        // Verify the outbox entry is present before the crash.
        let outboxBefore = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(outboxBefore.count == 1, "outbox must have 1 entry before simulated crash")

        // Simulate death: disable A, fresh engine on same storage.
        let freshA = try await fixture.restartEngine(fixture.engineA, storage: fixture.storageA)

        // On restart, drainLeftovers found the pending entry. Verify it's still there.
        let outboxAfterRestart = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(outboxAfterRestart.count == 1, "outbox entry must survive disable/enable cycle")

        // Push with the fresh engine — drains the surviving outbox entry.
        let pushResult = try await freshA.push()
        #expect(pushResult.pushed == 1, "fresh engine must push the surviving outbox entry")

        // B pulls and receives the row.
        _ = try await fixture.engineB.pull()

        let onB = try await fixture.queryB(id: rowID)
        #expect(onB != nil, "B must have the row after A's crash-and-recover push")
        #expect(onB?["title"] == .text("survive-crash"), "row content must be intact after crash recovery")

        // Verify outbox is now empty.
        let outboxFinal = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(outboxFinal.count == 0, "outbox must be empty after successful push")
    }

    // MARK: - (2) Die mid-push (transport accepted, outbox not confirmed)

    /// Models the crash window between transport success and outbox confirm:
    /// the record lands in the cloud but the outbox entry is never deleted.
    /// Simulation: push normally (transport + confirm), then re-inject the
    /// outbox entry (as if confirm did not run), restart, and push again.
    /// The cloud already has the record (same HLC); the fake's HLC-aware merge
    /// accepts the duplicate push without creating a duplicate record.
    /// B must end up with exactly one copy of the row — no divergence.
    ///
    /// This scenario also checks the .uuid type tag: the re-pushed record carries the
    /// discriminator in the moot_sync_type_tags map, so B decodes it as .uuid, not .text,
    /// and the upsert deduplicates correctly.
    @Test("(2) re-push after mid-push crash is idempotent — no duplicate divergence")
    func rePushAfterMidPushCrashIsIdempotent() async throws {
        let fixture = try await TwoEstateFixture.make()
        await fixture.detachAutomaticPush()
        let rowID = UUID()

        // Write on A.
        try await fixture.writeA(row: ["id": .uuid(rowID), "title": .text("idempotent-push"), "value": .int(42)])

        // Capture outbox entry before first push (we'll re-inject it after).
        let batch = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(batch.count == 1, "must have 1 outbox entry before push")
        let originalEntry = batch[0]

        // Push A normally (transport succeeds, outbox confirmed).
        let firstPush = try await fixture.engineA.push()
        #expect(firstPush.pushed == 1, "first push must deliver the record")

        // Outbox now empty (confirm ran).
        let afterConfirm = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(afterConfirm.count == 0, "outbox must be empty after confirm")

        // Simulate "confirm did not run": re-inject the same entry (same HLC, same data).
        // OutboxStore.append coalesces by (table_name, row_key); since the outbox is
        // empty now, the re-injected entry inserts fresh (no coalescing conflict).
        // This models the crash state where transport succeeded but confirm was lost.
        let reinjected = OutboxEntry(
            id: UUID(),
            tableName: originalEntry.tableName,
            rowKey: originalEntry.rowKey,
            event: originalEntry.event,
            valuesData: originalEntry.valuesData,
            hlcWireBytes: originalEntry.hlcWireBytes,
            enqueuedAt: originalEntry.enqueuedAt,
            retryCount: 0,
            isParked: false,
            columnHLCsData: originalEntry.columnHLCsData
        )
        try await OutboxStore.append(entry: reinjected, to: fixture.storageA)

        let outboxSimulated = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(outboxSimulated.count == 1, "re-injected entry must appear in outbox (crash simulation)")

        // Restart A (outbox re-injected entry survives disable/enable).
        let freshA = try await fixture.restartEngine(fixture.engineA, storage: fixture.storageA)

        // Push with fresh engine — re-pushes the same record.
        // Cloud already has it at the same HLC; HLC-aware merge: inHLC >= exHLC
        // (equal) → accepts the record again (same data, no duplicate).
        let rePush = try await freshA.push()
        #expect(rePush.pushed == 1, "re-push must succeed (idempotent: same HLC accepted by cloud)")

        // B pulls and must see exactly ONE row.
        _ = try await fixture.engineB.pull()

        let metaB = try await fixture.syncMetaB(table: "items")
        #expect(metaB.count == 1,
                "B must have exactly 1 sync-meta entry (no duplicate from idempotent re-push)")

        let onB = try await fixture.queryB(id: rowID)
        #expect(onB != nil, "B must have the row after idempotent re-push")
        #expect(onB?["title"] == .text("idempotent-push"))
        #expect(onB?["value"] == .int(42))
    }

    // MARK: - (3) Die after pull applied, before token persisted

    /// The change token is persisted in the _ck_change_token side table.
    /// If the process dies after applying a pull batch but before the token is
    /// saved, the next enable() loads a nil token and re-pulls the full zone.
    ///
    /// With CloudZoneFake the token is always nil (full re-pull on every call),
    /// so every restart is in the "token not persisted" state. This test verifies
    /// that re-applying the same batch is idempotent under lastWriterWinsByHLC:
    /// same-HLC re-apply does NOT skip (decoded.hlc < localHLC is false when equal),
    /// but the upsert is idempotent (same values, same key → no change).
    ///
    /// B must have exactly 1 copy with the correct values after 2 pull rounds.
    @Test("(3) re-pull after crash before token persist is idempotent under LWW")
    func rePullAfterCrashIsIdempotent() async throws {
        let fixture = try await TwoEstateFixture.make()
        await fixture.detachAutomaticPush()
        let rowID = UUID()

        // A writes and pushes.
        try await fixture.writeA(row: ["id": .uuid(rowID), "title": .text("re-pull-safe"), "value": .int(99)])
        _ = try await fixture.engineA.push()

        // B pulls once (applies the row).
        let pull1 = try await fixture.engineB.pull()
        #expect(pull1.pulled >= 1, "B must pull at least 1 record on first pull")

        let onB_after1 = try await fixture.queryB(id: rowID)
        #expect(onB_after1 != nil, "B must have the row after first pull")

        // Simulate crash: restart B (in-memory token is gone; storage token is nil
        // since the fake always returns nil changeToken).
        let freshB = try await fixture.restartEngine(fixture.engineB, storage: fixture.storageB)

        // B re-pulls the full zone (same records again — this is the "before token
        // persisted" scenario). The LWW gate sees same-HLC: decoded.hlc < localHLC
        // is false, so upsert runs (same values → no change). No duplicate rows.
        let pull2 = try await freshB.pull()
        #expect(pull2.conflicts == 0, "re-pull of same batch must have 0 conflicts")

        // B must still have exactly 1 row with the correct values.
        let metaB = try await fixture.syncMetaB(table: "items")
        #expect(metaB.count == 1, "B must have exactly 1 sync-meta entry after re-pull")

        let onB_after2 = try await fixture.queryB(id: rowID)
        #expect(onB_after2 != nil, "row must still be present after re-pull")
        #expect(onB_after2?["title"] == .text("re-pull-safe"), "value must be unchanged after re-pull")
        #expect(onB_after2?["value"] == .int(99))
    }
}

// MARK: - Determinism note

// Each test builds a fresh TwoEstateFixture (fresh InMemoryStorage and CloudZoneFake),
// so no mutable state is shared between test runs.
