// SignalQueueSharedBackendTests+K327Sweep.swift
// K-327 cases 6-8: the stale in-flight sweep of the signals stream respects live drain leases.
// Design notes and the full contract list: SignalQueueSharedBackendTests.swift.

import Testing
import Foundation
import PersistenceKit
import QueueKit
import SubstrateTypes
@testable import GeniusLocusKit

extension SignalQueueSharedBackendTests {

    // MARK: - K-327. Signals sweep respects live drain leases

    @Test
    func k327SweepStaleInFlightReturnsStaleSignalsRowToNew() async throws {
        let dir = tempEstateDir(prefix: "glk-signal-queue")
        defer { cleanup(dir: dir) }
        let (kit, handle, _) = try await openSQLiteEstate(at: dir, ownerIdentifier: "signal-queue-test-owner")
        let scheduler = try await kit.ensureScheduler(for: handle)
        let queue = await scheduler.queue
        let signals = StreamID(rawValue: "signals")
        let job = Job(
            id: JobID(rawValue: "k327-stale-0001"),
            streamID: signals,
            submittedAt: HLC(physicalTime: EpochMillis.from(fixedReferenceTime), logicalCount: 0, nodeID: 1),
            payload: Data("payload-k327-stale-0001".utf8))
        try await queue.send(job)
        let claimed = try await queue.drain(stream: signals, limit: 10)
        #expect(claimed.count == 1)
        #expect(claimed.first?.job.id == job.id)
        #expect(try await queue.inFlightCount(stream: signals) == 1)
        #expect(try await queue.pendingCount(stream: signals) == 0)

        await kit.sweepStaleInFlightJobs(for: handle, now: fixedReferenceTime)

        #expect(try await queue.inFlightCount(stream: signals) == 0,
            "the sweep must reclaim the stale signals row with no lease holder")
        #expect(try await queue.pendingCount(stream: signals) == 1,
            "the reclaimed row must be back in new")
        let again = try await queue.drain(stream: signals, limit: 10)
        #expect(again.count == 1)
        #expect(again.first?.job.id == job.id,
            "the same signal job must be claimable again")
    }

    @Test
    func k327SweepStaleInFlightLeavesRowWhenLeaseHeldByLiveOwner() async throws {
        let dir = tempEstateDir(prefix: "glk-signal-queue")
        defer { cleanup(dir: dir) }
        let (kit, handle, storage) = try await openSQLiteEstate(at: dir, ownerIdentifier: "signal-queue-test-owner")
        let scheduler = try await kit.ensureScheduler(for: handle)
        let queue = await scheduler.queue
        let signals = StreamID(rawValue: "signals")
        let job = Job(
            id: JobID(rawValue: "k327-held-0001"),
            streamID: signals,
            submittedAt: HLC(physicalTime: EpochMillis.from(fixedReferenceTime), logicalCount: 0, nodeID: 1),
            payload: Data("payload-k327-held-0001".utf8))
        try await queue.send(job)
        let claimed = try await queue.drain(stream: signals, limit: 10)
        #expect(claimed.count == 1)
        #expect(claimed.first?.job.id == job.id)
        #expect(try await queue.inFlightCount(stream: signals) == 1)

        let siblingCfg = try storage.configuration.queueSibling(filename: "queue.sqlite")
        guard case let .sqlite(queueURL, _) = siblingCfg.backend else {
            Issue.record("a SQLite estate must have a SQLite queue sibling")
            return
        }
        let estateDir = queueURL.deletingLastPathComponent()
        // DrainLease prefixes this token with the current, live process's PID.
        let drainer = DrainLease(directory: estateDir, stream: "signals",
            instanceToken: "live-drainer")
        try #require(drainer.tryAcquire(now: fixedReferenceTime))
        defer { drainer.release() }
        let probe = DrainLease(directory: estateDir, stream: "signals",
            instanceToken: "gc-probe-\(handle.estateUUID.uuidString)")
        try #require(probe.isHeldByOther(now: fixedReferenceTime),
            "the GC probe must see another live owner holding the signals lease")

        await kit.sweepStaleInFlightJobs(for: handle, now: fixedReferenceTime)

        #expect(try await queue.inFlightCount(stream: signals) == 1,
            "a live lease holder must protect the in-flight signals row")
        #expect(try await queue.pendingCount(stream: signals) == 0)
    }

    @Test
    func k327SweepStaleInFlightLeavesRowWhenSameEstateSiblingHoldsLease() async throws {
        let dir = tempEstateDir(prefix: "glk-signal-queue")
        defer { cleanup(dir: dir) }
        let (kit, handle, storage) = try await openSQLiteEstate(at: dir, ownerIdentifier: "signal-queue-test-owner")
        let scheduler = try await kit.ensureScheduler(for: handle)
        let queue = await scheduler.queue
        let signals = StreamID(rawValue: "signals")
        let job = Job(
            id: JobID(rawValue: "k327-sibling-held-0001"),
            streamID: signals,
            submittedAt: HLC(physicalTime: EpochMillis.from(fixedReferenceTime), logicalCount: 0, nodeID: 1),
            payload: Data("payload-k327-sibling-held-0001".utf8))
        try await queue.send(job)

        // Unlike Rust, Swift caches one scheduler per handle, so a second lane
        // cannot be minted here. Acquire the scheduler's own drainLease instead:
        // it carries the owner any same-kit sibling lane would share, which the
        // distinct GC probe must still recognize as another live owner.
        let schedulerLease = await scheduler.drainLease
        let drainer = try #require(schedulerLease)
        try #require(drainer.tryAcquire(now: fixedReferenceTime))
        defer { drainer.release() }
        #expect(!drainer.isHeldByOther(now: fixedReferenceTime),
            "the scheduler's own lease cannot distinguish a same-owner sibling")
        let siblingCfg = try storage.configuration.queueSibling(filename: "queue.sqlite")
        guard case let .sqlite(queueURL, _) = siblingCfg.backend else {
            Issue.record("a SQLite estate must have a SQLite queue sibling")
            return
        }
        let probe = DrainLease(directory: queueURL.deletingLastPathComponent(),
            stream: "signals", instanceToken: "gc-probe-\(handle.estateUUID.uuidString)")
        try #require(probe.isHeldByOther(now: fixedReferenceTime))
        let claimed = try await queue.drain(stream: signals, limit: 10)
        #expect(claimed.count == 1)
        #expect(claimed.first?.job.id == job.id)
        #expect(try await queue.inFlightCount(stream: signals) == 1)

        await kit.sweepStaleInFlightJobs(for: handle, now: fixedReferenceTime)

        #expect(try await queue.inFlightCount(stream: signals) == 1,
            "the GC probe must protect a same-owner sibling's live in-flight row")
        #expect(try await queue.pendingCount(stream: signals) == 0)
    }
}
