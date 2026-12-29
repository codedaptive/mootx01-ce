// EstateHostTests.swift (AriaResidentIntegrationTests)
//
// Tests of the per-estate host (EstateHost) that wait on real work. T8 (a stop
// issued mid-claim waits for the claim) waits on a real 300 ms claim sleep, so
// it lives in the integration group, here. The first-tick graph-analytics tests
// are in EstateHostTests+FirstTickGraphAnalytics.swift and
// EstateHostTests+FirstTickGovernorNow.swift; their shared fixtures are in
// EstateHostTests+Support.swift. The duty-state test that reads starting while
// a start is in flight is in EstateHostTests+DutyStateStarting.swift. Every
// estate here is in memory and lives in one GeniusLocusKit.
//
// Hosts in these tests never reach the platform governor pool:
// `makeHostConfig(_:)` (AriaResidentTestSupport) sets the pool locations to
// nil, which skips the pool reduce.

import Foundation
import Testing
import AriaMCP
import AriaResidentTestSupport
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ObserverSink
import IntellectusLib
@testable import AriaResident

@Suite("EstateHost lifecycle and mount composition", .serialized, .scratchDirectory)
struct EstateHostTests {

    /// Writes one line to stderr. Stdout carries only JSON-RPC in this lane,
    /// so measurements go to stderr.
    private func note(_ line: String) {
        try? FileHandle.standardError.write(contentsOf: Data((line + "\n").utf8))
    }

    @Test func residentWorkersEndQuietlyWhenTheEstateCloses() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        var config = makeHostConfig(.caller, dutyCadenceSeconds: 1)
        config.fastCadenceSeconds = 1
        config.slowDutySeconds = 1
        config.anomalySweepSeconds = 1
        let host = EstateHost(kit: kit, handle: handle, config: config)
        try await host.start()
        #expect(host.liveWorkerCount == 12)

        try await kit.close(handle)
        let deadline = ContinuousClock.now + .seconds(5)
        // The preference reconciler is also in the ledger, but is not a duty worker.
        while host.liveWorkerCount > 1 && ContinuousClock.now < deadline {
            try await Task.sleep(for: .milliseconds(20))
        }
        #expect(host.liveWorkerCount == 1)
        let stopped = await host.stopSignal.isStopped
        #expect(!stopped)
        _ = await host.stop()
    }

    // MARK: - T8 stop between claims

    @Test("T8 a stop issued mid-claim waits for the claim and starts no next claim",
          .timeLimit(.minutes(1)))
    func t8StopWaitsForClaimInFlight() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let host = EstateHost(kit: kit, handle: handle, config: makeHostConfig(.host))
        let probe = EstateHostClaimProbe()
        await host.addTestWorker {
            await probe.begin()
            do {
                // A claim is never cancelled. This sleep has to run to its end,
                // so a cancelled sleep is a violation and is recorded as one.
                try await Task.sleep(for: .milliseconds(300))
                await probe.finish(at: ContinuousClock.now)
            } catch {
                await probe.interrupted()
            }
        }
        try await host.start()
        try await waitUntil { await probe.started >= 1 }

        let issued = ContinuousClock.now
        let report = await host.stop()
        let returned = ContinuousClock.now
        let latency = returned - issued

        let snapshot = await probe.snapshot()
        #expect(snapshot.started == 1)
        #expect(snapshot.cutShort == 0)
        #expect(snapshot.completed == 1)
        let completedAt = try #require(snapshot.completedAt)
        // The claim was still in flight when stop was issued...
        #expect(completedAt > issued)
        // ...and stop returned only after the claim completed.
        #expect(completedAt <= returned)
        #expect(report.liveWorkersAtClose == 0)

        note("EstateHost T8: stop latency \(latency) with a 300 ms claim in flight")
    }
}

// MARK: - Probes shared between a test body and the host's worker

/// What the T8 worker body saw. The body runs on the host's worker and the test
/// reads it after stop returns, so the counts live in an actor.
private actor EstateHostClaimProbe {
    struct Snapshot: Sendable {
        let started: Int
        let completed: Int
        let cutShort: Int
        let completedAt: ContinuousClock.Instant?
    }

    private var startedCount = 0
    private var completedCount = 0
    private var cutShortCount = 0
    private var completedInstant: ContinuousClock.Instant?

    var started: Int { startedCount }

    func begin() { startedCount += 1 }

    func finish(at instant: ContinuousClock.Instant) {
        completedCount += 1
        completedInstant = instant
    }

    func interrupted() { cutShortCount += 1 }

    func snapshot() -> Snapshot {
        Snapshot(started: startedCount, completed: completedCount,
                 cutShort: cutShortCount, completedAt: completedInstant)
    }
}
