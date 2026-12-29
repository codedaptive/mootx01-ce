// ChunkClockRefusalTests: content refusal tests. The suite and its traits are declared in ChunkClockRefusalTests.swift.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Testing
@testable import CorpusKit

extension ChunkClockRefusalTests {
    /// The content engine twin of G5: the ingest failure hook throws the refusal, so
    /// the drain makes one attempt, replies the job blocked, records the content as
    /// refused, and counts it as owed.
    @Test func contentRefusalIsRepliedBlockedOnceAndOwed() async throws {
        let f = try await RefusalContentFixture.make()
        let calls = RefusalCallCounter()
        await f.engine._armIngestFailureHook { _ in
            calls.next()
            throw CorpusKitError.counterExhausted
        }
        try await f.enqueueUpsert()

        let pass = try await f.engine.drainContentPassOnce()
        #expect(pass.claimed == 1 && pass.deferredBusy == 0)
        #expect(calls.count == 1, "a permanent refusal is not retried; attempts: \(calls.count)")
        let depth = try await f.depth()
        #expect(depth.pending == 0 && depth.inFlight == 0, "the job is terminal: off both frontiers")
        #expect(try await f.completedCount() == 1, "one terminal reply")
        #expect(try await f.terminalStatuses() == ["blocked"], "the persisted reply is blocked, not done")
        let second = try await f.engine.drainContentPassOnce()
        #expect(second.claimed == 0 && second.deferredBusy == 0, "a second drain claims no work")
        #expect(calls.count == 1, "a second drain must not retry the refusal; attempts: \(calls.count)")
        #expect(try await f.terminalStatuses() == ["blocked"], "the second drain leaves the reply blocked")
        #expect(try await f.engine.ingestRefusedContent() == [f.record.id: CorpusKitError.counterExhausted])
        #expect(try await f.engine.ingestBlockedOwed() == 1)
        #expect(try await f.isIndexed() == false)
    }

    /// The refused content record leaves once the content is indexed. A repair clears
    /// the hook, and a later change re-enqueues the record, as GLK's reindex sweep (`reindexMissing`) does.
    @Test func contentRefusalLeavesTheRecordWhenIndexed() async throws {
        let f = try await RefusalContentFixture.make()
        await f.engine._armIngestFailureHook { _ in throw CorpusKitError.counterExhausted }
        try await f.enqueueUpsert()
        _ = try await f.engine.drainContentPassOnce()
        #expect(try await f.engine.ingestBlockedOwed() == 1)

        await f.engine._armIngestFailureHook(nil)
        try await f.enqueueUpsert(at: 1)
        _ = try await f.engine.drainContentPassOnce()
        #expect(try await f.isIndexed())
        #expect(try await f.engine.ingestBlockedOwed() == 0)
        #expect(try await f.engine.ingestRefusedContent().isEmpty)
    }

    /// Only the counterExhausted refusal is permanent. Every other error keeps the
    /// retry budget it has today.
    @Test func onlyCounterExhaustedIsAPermanentRefusal() {
        #expect(CorpusKitError.counterExhausted.isPermanentRefusal)
        #expect(!CorpusKitError.storeUnavailable("store").isPermanentRefusal)
        #expect(!CorpusKitError.staleRevision("stale").isPermanentRefusal)
        #expect(!CorpusKitError.drainTimeout(pending: 1, inFlight: 0).isPermanentRefusal)
    }
}
