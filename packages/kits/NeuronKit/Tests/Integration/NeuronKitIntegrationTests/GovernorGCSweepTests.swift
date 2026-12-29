// GovernorGCSweepTests.swift
//
// Tests for the AutonomicGovernor GC sweep: the cadence gate in tick() and the
// K-327 reclaim of stale signals rows that the sweep performs.
//
// The GC sweep is a governor duty that fires every 30 s (default) to reclaim
// stale "cur" rows left by crashed drainers that the on-mount reclaim in
// CorpusKit and DreamCommand didn't catch.
//
// Success criteria:
//   1. First tick always fires the sweep (lastGCSweepFired is nil at startup).
//   2. Second tick does NOT fire when the interval hasn't elapsed (large interval).
//   3. Second tick fires when gcSweepIntervalMs = 0 (every-tick test knob).
//   4. (K-327) A tick that fires the sweep, with a standing-signals lane minted,
//      returns a claimed, unreplied "signals" row to new. The test drives the real
//      tick() and the real tracked sweep duty, and calls no sweep or reclaim
//      function directly.
//
// Tests 1-3 run the governor over FakeGovernorSubstrate and read
// GovernorReport.gcSweepFired; they open no estate. Test 4 uses an SQLite
// estate in a scratch directory through the public governor init. The sweep acts
// only on SQLite-backed estates, because its lease files sit beside
// estate.sqlite, and it reads the signals lane only once a scheduler has been
// minted.
//
// Every tick test holds the shared Intellectus lock and joins duties inside it.
// Test 4's governor wires the production THETA hook, which reports even on an
// empty estate; tests 1-3 reach no emitter over the fake and keep their
// wrappers as committed.

import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
@testable import NeuronKit

// MARK: - K-327 fixtures

/// The K-327 test's fixed clock. Reclaim does not read the age of a claim, so any
/// valid instant serves. This is the epoch second the Rust twin plants its claim at.
private let gcSweepK327Now = Date(timeIntervalSince1970: 1_700_000_000)

/// The signals lane's stream id. The standing-signal scheduler drains this stream,
/// and the GC sweep reclaims it.
private let gcSweepSignalsStream = StreamID(rawValue: "signals")

/// A fresh, empty directory under the system temp dir for one SQLite estate.
private func gcSweepScratchDir() throws -> URL {
    let base = URL(fileURLWithPath: NSTemporaryDirectory(), isDirectory: true)
    let dir = base.appendingPathComponent("governor-gc-k327-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    return dir
}

/// A signal with an event trigger whose emit writes nothing. The test needs the
/// lane minted, not any emission. An event trigger has no wall-clock next-due, so
/// a governor tick never fires it.
private func gcSweepQuietEventSignal(name: String) -> SignalSpec {
    SignalSpec(name: name, trigger: .event(name: name), emit: { _ in [] })
}

/// A signals-stream job with a fixed id, submitted at the fixed HLC the Rust twin uses.
private func gcSweepSignalJob(id: String) -> Job {
    Job(
        id: JobID(rawValue: id),
        streamID: gcSweepSignalsStream,
        submittedAt: HLC(physicalTime: 1_700_000_000_000, logicalCount: 0, nodeID: 1),
        priority: 50,
        payload: Data("payload-\(id)".utf8))
}

/// Opens the estate's queue.sqlite sibling with the same derivation the scheduler
/// uses: the sibling configuration from the estate's storage, the QueueKit schema,
/// and a QueueKit over the PersistenceKit backend. The test plants and inspects
/// signals rows through this handle. The sweep reaches the same file through the
/// scheduler's own connection.
private func gcSweepOpenQueueSibling(of storage: SQLiteStorage) async throws -> QueueKit {
    let siblingCfg = try storage.configuration.queueSibling(filename: "queue.sqlite")
    let siblingStorage = try SQLiteStorage(configuration: siblingCfg)
    try await PersistenceKitBackend.openSchema(on: siblingStorage)
    return QueueKit(backend: PersistenceKitBackend(storage: siblingStorage))
}

@Suite("AutonomicGovernor GC sweep: cadence and K-327 reclaim (Mission #54 Part C)", .serialized)
struct GovernorGCSweepTests {

    // MARK: - Infrastructure

    /// The governor over a fresh FakeGovernorSubstrate. Every other cadence is
    /// Int.max, there are no handlers and no pool paths; the GC sweep cadence is
    /// the knob under test.
    private func makeGovernor(gcSweepIntervalMs: Int) -> AutonomicGovernor {
        FakeGovernorSubstrate().makeGovernor(gcSweepIntervalMs: gcSweepIntervalMs)
    }

    /// The governor over an open estate, for the K-327 test, through the public
    /// init. Graph centrality and preference still scan on the first tick;
    /// Int.max cadences suppress repeat scans.
    /// Nil handlers disable graph analytics and topology, and nil pool paths disable
    /// pool reduce. The GC sweep cadence is the knob under test.
    private func makeGovernor(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        gcSweepIntervalMs: Int
    ) -> AutonomicGovernor {
        AutonomicGovernor(
            kit: kit,
            handle: handle,
            baseTickMs: 0,
            graphAnalyticsIntervalMs: Int.max,
            graphCentralityIntervalMs: Int.max,
            preferenceIntervalMs: Int.max,
            topologyCadenceMs: Int.max,
            poolReduceCadenceMs: Int.max,
            topologyHandler: nil,
            topologyFingerprintLoader: nil,
            topologyGate: nil,
            graphAnalyticsHandler: nil,
            poolDirectory: nil,          // suppress pool reduce
            poolTableArtifactURL: nil,
            gcSweepIntervalMs: gcSweepIntervalMs
        )
    }

    // MARK: 1. First tick always fires the GC sweep

    @Test("first tick fires GC sweep (lastGCSweepFired nil at startup)")
    func firstTickAlwaysFiresGCSweep() async throws {
        try await withSharedIntellectusLock {
            // With a large interval the sweep would never fire after the first tick —
            // but the first tick must fire regardless (catch orphaned cur rows at startup).
            let gov = makeGovernor(gcSweepIntervalMs: 99_999_999)
            let t0 = Date()
            let report = await gov.tick(now: t0)
            #expect(report.gcSweepFired == true,
                "first tick must always fire the GC sweep regardless of interval")
            await gov.stop()
        }
    }

    // MARK: 2. Second tick does NOT fire when interval has not elapsed

    @Test("second tick does not fire GC sweep before interval elapses")
    func secondTickDoesNotFireBeforeInterval() async throws {
        try await withSharedIntellectusLock {
            // 99-second interval; ticks 0.1 ms apart — sweep must not fire on second tick.
            let gov = makeGovernor(gcSweepIntervalMs: 99_000)
            let t0 = Date()
            let t1 = t0.addingTimeInterval(0.0001)   // 0.1 ms after t0

            _ = await gov.tick(now: t0)   // first tick fires the sweep
            let report2 = await gov.tick(now: t1)
            #expect(report2.gcSweepFired == false,
                "sweep must not fire on second tick when interval has not elapsed")
            await gov.stop()
        }
    }

    // MARK: 3. gcSweepIntervalMs = 0 fires every tick

    @Test("gcSweepIntervalMs = 0 causes sweep to fire on every tick")
    func zeroIntervalFiresEveryTick() async throws {
        try await withSharedIntellectusLock {
            // The zero-interval knob is used in tests to trigger the sweep every pass
            // without waiting for the 30 s production cadence.
            let gov = makeGovernor(gcSweepIntervalMs: 0)
            let t0 = Date()
            let t1 = t0.addingTimeInterval(0.0001)

            let report1 = await gov.tick(now: t0)
            let report2 = await gov.tick(now: t1)
            #expect(report1.gcSweepFired == true, "first tick must fire when interval = 0")
            #expect(report2.gcSweepFired == true, "second tick must fire when interval = 0")
            await gov.stop()
        }
    }

    // MARK: 4. K-327: the GC sweep returns a stale signals row to new through tick

    // slow: run alone, it awaits the process's one-time EideticLib FDC load (EstateFDCWarmup, about 55 s on 2026-11-08) before its live estate opens
    // Uses a SQLite estate and QueueKit sibling lease reclaim through the real tick and sweep.
    @Test("K-327: governor GC sweep returns a stale signals row to new through tick")
    func k327GCSweepReturnsStaleSignalsRowToNewThroughGovernor() async throws {
        try await withWarmSharedEstateLock {
            let dir = try gcSweepScratchDir()
            defer { try? FileManager.default.removeItem(at: dir) }

            // An SQLite estate in the scratch directory. Inject an in-memory identity
            // store because the default for a SQLite backend is the Keychain store.
            // This non-federating open does not mint an identity.
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(),
                backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"))))
            let owner = OwnerCredentials(ownerIdentifier: "governor-gc-k327-owner")
            _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: gcSweepK327Now)
            let kit = GeniusLocusKit()
            let handle = try await kit.open(
                storage: storage,
                owner: owner,
                identityKeyStore: InMemoryEstateIdentityKeyStore(),
                now: gcSweepK327Now)

            // Registering a signal mints the estate's scheduler, which creates the
            // queue.sqlite sibling and the signals lane. The sweep acts only on a lane
            // that exists.
            _ = try await kit.registerStandingSignal(
                gcSweepQuietEventSignal(name: "k327-probe"),
                in: handle,
                now: gcSweepK327Now)

            // Plant one signals row through the queue sibling, claim it, and never reply.
            // The row is now in flight with no live drain lease.
            do {
                let queue = try await gcSweepOpenQueueSibling(of: storage)
                try await queue.send(gcSweepSignalJob(id: "k327-stale-0001"))
                let claimed = try await queue.drain(stream: gcSweepSignalsStream, limit: 10)
                #expect(claimed.count == 1, "setup: the planted row must be claimed")
                #expect(claimed.first?.job.id == JobID(rawValue: "k327-stale-0001"),
                    "setup: the claimed row is the planted signal job")
                #expect(try await queue.inFlightCount(stream: gcSweepSignalsStream) == 1,
                    "setup: a claimed, unreplied row is in flight before the tick")
            }

            // The first tick fires the GC sweep regardless of cadence. The cadence is the
            // 30 s production default.
            let gov = makeGovernor(kit: kit, handle: handle, gcSweepIntervalMs: 30_000)
            let report = await gov.tick(now: gcSweepK327Now)
            #expect(report.gcSweepFired == true, "setup: the first tick fires the GC sweep")

            // The sweep runs as a tracked duty Task. stop() joins it, so the reclaim has
            // finished by the time stop() returns.
            await gov.stop()

            let queue = try await gcSweepOpenQueueSibling(of: storage)
            #expect(try await queue.inFlightCount(stream: gcSweepSignalsStream) == 0,
                "K-327: the governor's GC sweep must return a stale signals row to new")
            #expect(try await queue.pendingCount(stream: gcSweepSignalsStream) == 1,
                "the reclaimed row must be back in new")
        }
    }
}
