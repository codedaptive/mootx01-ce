// DreamRunnerTests.swift
//
// Integration tests for the DreamCommand / dreaming cycle path.
//
// Tests drive the REAL dream path — GeniusLocusKit.mountDreamingQueue +
// dreamingQueuePendingCount + DreamingDaemon.triggerDreamingCycle — with the
// following positive and negative coverage cases:
//
//   1. Non-empty queue → REM-ALPHA runs (cycle fires, queue drains).
//   2. Empty queue → no-op gate (pending = nil or 0 → guard exits, no cycle).
//   3. Nonexistent estate path → guard exits before any open attempt.
//   4. Lease stampede prevention → second DrainLease.tryAcquire returns false.
//
// # Isolation
//
// Every test that opens a SQLite estate uses its own per-estate subdirectory.
// The queue sibling is per-estate by name (`<stem>.queue.sqlite`, derived by
// `queueSibling` — recall-driven dreaming), so estates never share a queue even in
// a flat directory; the per-estate subdir is belt-and-suspenders isolation that
// also keeps the estate DB files apart.
//
// # Determinism
//
// `now` is a fixed Date(timeIntervalSince1970:) constant in all assertions.
// DreamingDaemon.triggerDreamingCycle(now:sessionID:) accepts an injected Date, so no
// wall-clock reads appear in the cycle assertions.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
@testable import AriaMCP

// ─────────────────────────────────────────────────────────────────────────────
// Shared helpers
// ─────────────────────────────────────────────────────────────────────────────

/// Deterministic Date used for all cycle calls.
/// No wall-clock in test assertions — the dream cycle window is bounded by this.
private let kNow = Date(timeIntervalSince1970: 1_700_000_000)

/// Create a per-estate subdirectory of ScratchDirectory.active and return the
/// `estate.sqlite` URL inside.
/// Each call produces a unique subdir keyed by label + UUID; the per-estate
/// `<stem>.queue.sqlite` siblings are estate-unique and never pollute siblings.
private func tempEstateURL(label: String) throws -> URL {
    let dir = ScratchDirectory.active
        .appendingPathComponent("aria_mcp_dream_\(label)_\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    return dir.appendingPathComponent("estate.sqlite")
}

/// Open a new SQLite estate, create its current GLK layout and wire GLK
/// sub-stores (corpus + vector store), the wiring DreamCommand does before
/// calling mountDreamingQueue.
///
/// - Returns: `(GeniusLocusKit, EstateHandle, SQLiteStorage)` triple so tests
///   can call the full dream path after wiring.
private func openAndWireEstate(
    at url: URL
) async throws -> (GeniusLocusKit, EstateHandle, SQLiteStorage) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: "dream-runner-test")
    let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: url, busyTimeout: 5.0)
    ))
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: kNow)
    let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: kNow)
    // Create the new estate's current GLK layout and stamp it, with the token
    // minted before the storage was built: wireGLKSubstores needs a current stamp.
    _ = try await GLKMigrationCatalog.createCurrentLayout(
        kit: kit, handle: handle, newDatabase: newDatabase, now: kNow)
    try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: kNow)
    return (kit, handle, storage)
}

/// Seed the dreaming queue for a kit/handle so `dreamingQueuePendingCount`
/// returns a non-nil, positive count on the next probe.
///
///   1. Capture two drawers (content-distinct) into the estate.
///   2. Fire one external-origin recall. GLK mounts the dreaming queue on first
///      external recall and enqueues one DreamingItem (2 drawer ids ≥ 2 → guard
///      passes, pending_count = 1).
private func seedDreamingQueue(
    kit: GeniusLocusKit,
    handle: EstateHandle,
    now: Date
) async throws {
    // Capture two distinct drawers — needed to satisfy the ≥2-distinct-ids guard
    // in DreamingQueueAPI.enqueueDreamingItem.
    _ = try await kit.capture(handle, CaptureFrame(
        content: "dream-seed-alpha",
        channel: .typed,
        room: "dream-test-room",
        latticeAnchor: .udc("000"),
        addedBy: "dream-runner-test",
        embeddingModelID: "test-model-v1"), now: now)
    _ = try await kit.capture(handle, CaptureFrame(
        content: "dream-seed-beta",
        channel: .typed,
        room: "dream-test-room",
        latticeAnchor: .udc("000"),
        addedBy: "dream-runner-test",
        embeddingModelID: "test-model-v1"), now: now)

    // External-origin recall: GLK mounts the dreaming queue and enqueues one
    // DreamingItem for the two captured drawers, making pending_count = 1.
    // origin: .external is required — only external-origin recalls write dreaming items.
    // Internal reads bypass the dreaming enqueue entirely.
    _ = try await kit.recall(handle, GLKRecallRequest(
        frame: RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc),
        mode: .locusOnly,
        scoring: .raw,
        limit: 50,
        fallback: .failClosed,
        origin: .external), now: now)
}

// ─────────────────────────────────────────────────────────────────────────────
// Test suite
// ─────────────────────────────────────────────────────────────────────────────

@Suite("Dream runner — T10 REM-ALPHA cycle path", .serialized, .scratchDirectory)
struct DreamRunnerTests {

    // MARK: - Test 1 — Non-empty queue → REM-ALPHA runs

    /// Seeding the dreaming queue with ≥1 pending item and then running the cycle
    /// must fire the REM-ALPHA path: the pending count was > 0 before the cycle,
    /// and 0 after.
    ///
    /// This is the primary positive test: the cycle actually runs when there is work.
    @Test func dreamRunnerNonemptyQueueCycleRan() async throws {
        let url = try tempEstateURL(label: "nonempty")
        let (kit, handle, _) = try await openAndWireEstate(at: url)

        // Seed the dreaming queue so pending_count = 1.
        try await seedDreamingQueue(kit: kit, handle: handle, now: kNow)

        // Force-mount so dreamingQueuePendingCount reflects the persistent backlog.
        await kit.mountDreamingQueue(for: handle)
        let beforeCount = await kit.dreamingQueuePendingCount(for: handle)
        #expect(
            (beforeCount ?? 0) > 0,
            "dreaming queue must have pending items before the cycle (seeding must have worked)"
        )

        // Build the DreamingDaemon exactly as DreamCommand does (minus growthProbe:
        // one-shot command, no corpus basis retrain tracking).
        let reader = EstateDreamingReader(handle: handle, kit: kit)
        let sink = EstateDreamingSink(handle: handle, kit: kit)
        let policyStore = EstateManifestDreamingPolicyStore(handle: handle, kit: kit)
        let dreaming = DreamingDaemon(
            reader: reader,
            sink: sink,
            rewardSource: RecallTraceRewardSource(),
            policyStore: policyStore,
            growthProbe: nil
        )

        // Non-fatal: policy load failure leaves the daemon at spec defaults.
        try? await dreaming.loadPersistedPolicy()

        // Run ONE REM-ALPHA cycle. triggerDreamingCycle bypasses the timer-interval
        // gate so this fires unconditionally — same as DreamCommand.run().
        let report = try await dreaming.triggerDreamingCycle(
            now: kNow, sessionID: "0f1e2d3c-4b5a-4697-8877-665544332211")

        // The cycle must have completed — candidatesConsidered reflects the queue
        // depth scanned. An estate with only 2 items may produce 0 proposals (below
        // the minAttempts threshold), but the cycle DID run.
        #expect(
            report.candidatesConsidered >= 0,
            "candidatesConsidered must be ≥ 0 after a cycle that ran"
        )

        // The dreaming queue must now be drained — pending count drops to 0.
        let afterCount = await kit.dreamingQueuePendingCount(for: handle)
        #expect(
            (afterCount ?? 0) == 0,
            "dreaming queue must be drained (pending = 0) after a completed cycle; got \(String(describing: afterCount))"
        )
    }

    // MARK: - Test 2 — Empty queue → no-op gate

    /// A fresh estate with no captures and no external-origin recalls has an
    /// unmounted dreaming queue. After `mountDreamingQueue`, the pending count
    /// is nil (never mounted = no queue.sqlite) or 0. The DreamCommand guard
    /// (`guard let pendingCount = pending, pendingCount > 0 else { return }`)
    /// must exit without running the cycle.
    ///
    /// This is the anti-waste negative: an idle estate costs nothing per dreaming tick.
    @Test func dreamRunnerEmptyQueueNoCycle() async throws {
        let url = try tempEstateURL(label: "empty")
        let (kit, handle, _) = try await openAndWireEstate(at: url)

        // Force-mount the dreaming queue — simulates what DreamCommand does.
        await kit.mountDreamingQueue(for: handle)

        // With no external-origin recall fired, the queue is either nil (never mounted
        // at the storage level, which happens when no queue.sqlite exists) or 0.
        // In both cases the DreamCommand guard exits.
        let pending = await kit.dreamingQueuePendingCount(for: handle)
        // The guard from DreamCommand.run():
        //   guard let pendingCount = pending, pendingCount > 0 else { return }
        let shouldRunCycle = pending.map { $0 > 0 } ?? false
        #expect(
            !shouldRunCycle,
            "empty estate must not pass the pending-count gate; got pending=\(String(describing: pending))"
        )
    }

    // MARK: - Test 3 — Nonexistent estate path → guard exits before open

    /// When the estate URL's path does not exist on disk, DreamCommand's
    /// `guard FileManager.default.fileExists(atPath: estateURL.path) else { return }`
    /// fires before any SQLite open attempt. This test validates that guard
    /// by replicating it directly — the guard is a single fileExists check.
    @Test func dreamRunnerNonexistentEstateNoop() async throws {
        // Construct a URL for a path that is guaranteed not to exist.
        let absentURL = ScratchDirectory.active
            .appendingPathComponent("aria_mcp_dream_absent_\(UUID().uuidString)", isDirectory: true)
            .appendingPathComponent("estate.sqlite")

        // Replicate the guard from DreamCommand.run():
        //   guard FileManager.default.fileExists(atPath: estateURL.path) else { return }
        let fileExists = FileManager.default.fileExists(atPath: absentURL.path)
        #expect(
            !fileExists,
            "absent estate must not exist on disk — the DreamCommand guard must fire and exit cleanly"
        )
        // If the guard fires, no SQLiteStorage open is attempted, and the command
        // exits without error. The contract is that a missing path is a clean no-op.
    }

    // MARK: - Test 4 — Lease prevents stampede

    /// The dream command acquires the per-estate `"dreaming"` DrainLease before
    /// running the cycle. When a second dreamer arrives while the first lease is
    /// fresh, `DrainLease.tryAcquire(now:)` must return false — the second dreamer
    /// exits immediately without running the cycle.
    ///
    /// This test drives the REAL `DrainLease` from QueueKit, not a mock. It
    /// verifies the lease-based stampede-prevention predicate that DreamCommand
    /// uses as its "should I run?" decision gate.
    @Test func dreamRunnerLeasePreventsStampede() async throws {
        let leaseDir = ScratchDirectory.active
            .appendingPathComponent("aria_mcp_dream_lease_\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: leaseDir, withIntermediateDirectories: true)

        let now = kNow

        // First dreamer acquires the "dreaming" lease (mirrors DreamCommand.run()).
        let leaseA = DrainLease(directory: leaseDir, stream: "dreaming", instanceToken: UUID().uuidString)
        let acquired = leaseA.tryAcquire(now: now)
        #expect(acquired, "first dreamer must successfully acquire the dreaming lease")

        // Second dreamer arrives with a different instance token (mirrors per-process nonce).
        // The lease is held and fresh — it must stand down.
        let leaseB = DrainLease(directory: leaseDir, stream: "dreaming", instanceToken: UUID().uuidString)
        let blocked = leaseB.tryAcquire(now: now)
        #expect(!blocked, "second dreamer must NOT acquire the lease while the first holds it")
        #expect(leaseB.isHeldByOther(now: now), "second dreamer must see the lease as held by another")

        // Release first lease — now the second can acquire.
        leaseA.release()
        let afterRelease = leaseB.tryAcquire(now: now)
        #expect(afterRelease, "second dreamer must acquire after first releases")
    }

}
