// ContentDrainBusyStoreTests.swift — a busy store is not a job failure.
//
// While another connection holds the SQLite write lock (a bulk import writing
// its batches) the content drain's index work meets SQLITE_BUSY. That must
// leave the job pending and back the worker off — never reply `.blocked`,
// which is terminal. Every other failure keeps the attempt limit and the
// `.blocked` reply, and a blocked record stays visible as owed.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import Synchronization
import Testing
import CorpusKitTestSupport
@testable import CorpusKit

@Suite("Content drain: busy store", .serialized)
struct ContentDrainBusyStoreTests {

    @Test("a busy store leaves the job pending and never blocks it")
    func busyStoreLeavesJobPending() async throws {
        let f = try await BusyFixture.make()
        let calls = CallCounter()
        await engine(f)._armIngestFailureHook { _ in
            if calls.next() < 2 { throw Self.busyStoreError }
        }
        try await f.enqueueUpsert()

        for passNumber in 1...2 {
            let pass = try await f.engine.drainContentPassOnce()
            #expect(pass.claimed == 1 && pass.deferredBusy == 1, "pass \(passNumber)")
            let depth = try await f.depth()
            #expect(depth.pending == 1, "the busy job is back on the pending frontier")
            #expect(depth.inFlight == 0, "nothing stays claimed")
            #expect(try await f.completedCount() == 0, "a busy job is never replied")
        }
        // One attempt per pass: the busy store does not burn the in-place
        // retry budget (contentIngestMaxAttempts would have made it 6).
        #expect(calls.count == 2)

        let pass = try await f.engine.drainContentPassOnce()
        #expect(pass.claimed == 1 && pass.deferredBusy == 0)
        let depth = try await f.depth()
        #expect(depth.pending == 0 && depth.inFlight == 0)
        #expect(try await f.completedCount() == 1)
        #expect(try await f.isIndexed(), "the record is indexed once the store clears")
        #expect(try await f.engine.ingestBlockedOwed() == 0, "a busy store never blocks the record")
    }

    @Test("a non-busy failure still blocks after the attempt limit")
    func nonBusyFailureStillBlocks() async throws {
        let f = try await BusyFixture.make()
        let calls = CallCounter()
        await engine(f)._armIngestFailureHook { _ in
            _ = calls.next()
            throw Self.brokenStoreError
        }
        try await f.enqueueUpsert()

        let pass = try await f.engine.drainContentPassOnce()
        #expect(pass.claimed == 1 && pass.deferredBusy == 0)
        #expect(calls.count == CorpusContentEngine.contentIngestMaxAttempts)
        let depth = try await f.depth()
        #expect(depth.pending == 0 && depth.inFlight == 0, "the job is terminal: off both frontiers")
        #expect(try await f.completedCount() == 1)
        #expect(try await f.isIndexed() == false)
        #expect(try await f.engine.ingestBlockedOwed() == 1,
                "the blocked record is owed its index even though the queue reads empty")
    }

    @Test("a blocked record stops being owed once it is indexed")
    func blockedRecordHealsWhenIndexed() async throws {
        let f = try await BusyFixture.make()
        await engine(f)._armIngestFailureHook { _ in throw Self.brokenStoreError }
        try await f.enqueueUpsert()
        _ = try await f.engine.drainContentPassOnce()
        #expect(try await f.engine.ingestBlockedOwed() == 1)

        // Repair: the fault clears and a sweep re-enqueues the record, as GLK's
        // reindex sweep (`reindexMissing`) does for every record with no index state.
        await engine(f)._armIngestFailureHook(nil)
        try await f.enqueueUpsert(at: 1)
        _ = try await f.engine.drainContentPassOnce()
        #expect(try await f.isIndexed())
        #expect(try await f.engine.ingestBlockedOwed() == 0)
    }

    @Test("a busy job holds back later jobs for the same content")
    func busyJobHoldsBackLaterJobs() async throws {
        let f = try await BusyFixture.make()
        let calls = CallCounter()
        await engine(f)._armIngestFailureHook { _ in
            _ = calls.next()
            throw Self.busyStoreError
        }
        try await f.enqueueUpsert()
        // A remove for the same content queued behind the busy upsert must not
        // run ahead of it: replayed later it would clear a newer index.
        try await f.engine.enqueueChange(
            .remove(id: f.record.id, revision: f.record.revision + 1),
            cursor: nil, writeInstant: f.now.addingTimeInterval(2))

        let pass = try await f.engine.drainContentPassOnce()
        #expect(pass.claimed == 2 && pass.deferredBusy == 2)
        #expect(calls.count == 1, "the remove was not attempted")
        let depth = try await f.depth()
        #expect(depth.pending == 2 && depth.inFlight == 0)
        #expect(try await f.completedCount() == 0)
    }

    @Test("a busy remove is deferred, not blocked")
    func busyRemoveIsDeferred() async throws {
        let f = try await BusyFixture.make()
        await engine(f)._armIngestFailureHook { _ in throw Self.busyStoreError }
        try await f.engine.enqueueChange(
            .remove(id: f.record.id, revision: f.record.revision + 1),
            cursor: nil, writeInstant: f.now)

        let pass = try await f.engine.drainContentPassOnce()
        #expect(pass.claimed == 1 && pass.deferredBusy == 1)
        let depth = try await f.depth()
        #expect(depth.pending == 1 && depth.inFlight == 0)
        #expect(try await f.engine.ingestBlockedOwed() == 0)
    }

}
