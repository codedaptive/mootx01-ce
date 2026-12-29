// DerivationObserverThreadBoundTests.swift
//
// Swift twin of the Rust gate `derivation_observer_thread_bound_tests::observe_calls_leave_a_bounded_thread_count`
// (docs/reference/GENIUSLOCUSKIT_SPEC.md, "Derivation observer delivery threads"). The gate's shape:
// 200 observer streams on one storage, then the streams are released; the resources they held must
// return to the baseline.
//
// Here the resource is the base subscription. `DerivedObserver.observe` on a derived table opens two
// base subscriptions (`kg_facts` changes and `drawers` sources), so 200 streams open 400. The counting
// wrapper sits UNDER `DerivationSyncStorage`, on the raw storage, for the reason given in
// `DelayedObserverStorage`: `DerivationSyncStorage` casts its base to `SensitivityFilteredStorage`.
// A base subscription is counted from the moment the wrapper hands it out until the wrapper stream's
// `onTermination` runs, which cancels its forwarder and so releases the base stream beneath it.
//
// The workload: 100 streams are iterated by a consumer Task that is then cancelled. The other 100 are
// never iterated: they are held, unread, while the source changes, and dropped at the release. Holding
// them keeps every stream open when the change lands, so all 200 hold a pending retraction (each source
// scan fails, because the access check throws). A stream dropped before the change would be torn down
// at once and could not hold one. After the release the expectations are: no base subscription stays
// live; each stream that had a pending source reports it abandoned exactly once; and no lookup failure
// is recorded after the last abandonment.
//
// The split of the two halves is read from the live count. While the never-iterated half is held it
// accounts for exactly 200 base subscriptions (100 streams x 2), so once the iterated half is cancelled
// the count must be exactly 200, and once the never-iterated half is dropped it must be 0.
//
// Every wait is on an event, never a clock, so a slow machine only makes the test take longer. The
// scan failures are awaited on the sink's `failures` stream. Each stream's teardown is awaited on
// `observerDidEnd`, which `DerivedObserver` calls after `RetractionRetryQueue.end()` has reported the
// stream's abandoned sources and after its worker, feed and retry-timer tasks have returned
// (DerivedObserver.swift, `DerivedObserver.observe`). Once a half's 100 signals are in, its
// base subscriptions are released and its abandonments recorded, so the counts are read then. The
// time limit turns a signal that never comes into a failure rather than a hang.
//
// Each `DerivedObserver.observe` call starts four tasks (the worker, the changes and sources feeds, the
// retry timers), and its `onTermination` cancels all four, ends the retry schedule, and reports each pending source abandoned
// once. Termination happens both when a consumer cancels and when an unread stream value is released.
// Swift has no per-observe thread at all: the tasks run on the cooperative pool. The Rust twin guards
// against a thread per observe call. This test fails on a base subscription that outlives its stream
// (the live count), a retry that reports a lookup failure after the last stream's abandonment (the
// failures after the last abandonment), and a teardown that never signals (the time limit).

import Foundation
import Testing
@testable import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory

// The per-half stream counts, live set, failure sink and access fault are in
// DerivationObserverThreadBoundTestsSupport.swift; the counting storage is in
// DerivationObserverThreadBoundTestsSupport+CountingStorage.swift.

@Suite("Derivation observer leaves a bounded set of subscriptions")
struct DerivationObserverThreadBoundTests {
    @Test(.timeLimit(.minutes(5))) func observeCallsLeaveABoundedThreadCount() async throws {
        let inner = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        try await inner.open(schema: .init(kitID: "DerivationObserverThreadBound", version: 1, tables: [
            .init(name: "drawers", columns: [.text("id"), .text("content"), .int("adjectiveBitmap")], primaryKey: ["id"]),
            .init(name: "kg_facts", columns: [.text("id"), .text("sourceDrawerID"), .text("payload")], primaryKey: ["id"]),
        ]))
        let live = LiveSubscriptionSet()
        let sink = ThreadBoundFailureSink()
        let (ended, endSignal) = AsyncStream<Void>.makeStream()
        let gate = DerivationSyncStorage(
            wrapping: SubscriptionCountingStorage(wrapping: inner, live: live),
            sourceAccess: { _, _ in throw ThreadBoundAccessFault.unavailable },
            reportFailure: { sink.record($0) },
            observerDidEnd: { endSignal.yield(()) })

        // Tier 16 passes the tier check, so the source's access is consulted on every scan.
        let drawer = UUID().uuidString.lowercased()
        let tier: Int64 = 16
        _ = try await inner.rowStore.insert(table: "drawers", values: [
            "id": .text(drawer), "content": .text("Private source body"), "adjectiveBitmap": .int(tier << 6)])
        _ = try await inner.rowStore.insert(table: "kg_facts", values: [
            "id": .text(UUID().uuidString.lowercased()), "sourceDrawerID": .text(drawer), "payload": .text("v0")])

        let events: Set<StorageEvent> = [.insert, .update, .delete]
        let streamCount = Self.streamsPerHalf * 2

        // First half: each stream is iterated by a consumer Task, cancelled at the release.
        var consumers: [Task<Void, Never>] = []
        for _ in 0..<Self.streamsPerHalf {
            let stream = gate.observer.observe(table: "kg_facts", events: events)
            consumers.append(Task { for await _ in stream {} })
        }
        // Second half: each stream is never iterated. It is held, not dropped, until the release, so it is
        // open when the source changes. A stream dropped before the change is torn down at once.
        var neverIterated: [AsyncStream<TableChange>] = []
        for _ in 0..<Self.streamsPerHalf {
            neverIterated.append(gate.observer.observe(table: "kg_facts", events: events))
        }
        #expect(live.count == streamCount * Self.baseSubscriptionsPerStream,
                "each observe holds its changes and drawers base subscriptions before anything is released")

        // The source changes while all 200 streams are open, so each one's scan fails and its source is pending.
        _ = try await inner.rowStore.update(table: "drawers",
            values: ["content": .text("Private source body, edited")],
            where: .eq(Column(table: "drawers", name: "id"), .text(drawer)))
        // Wait for the 200th first-attempt failure for this source; other spellings and retries are skipped.
        var firstScanFailures = 0
        for await failure in sink.failures {
            guard case .retractionLookupFailed(_, drawer, 1, _) = failure else { continue }
            firstScanFailures += 1
            if firstScanFailures == streamCount { break }
        }

        // Release, first half: cancel the iterated consumers, wait for them to return, then for their
        // 100 streams' teardown. The held never-iterated half still accounts for exactly 200 base subscriptions.
        var exits = ended.makeAsyncIterator()
        for consumer in consumers { consumer.cancel() }
        for consumer in consumers { await consumer.value }
        for _ in 0..<Self.streamsPerHalf { _ = await exits.next() }
        let heldHalf = Self.streamsPerHalf * Self.baseSubscriptionsPerStream
        #expect(live.count == heldHalf,
                "the iterated half released its base subscriptions; the held half keeps its 200 (live now: \(live.count))")

        // Release, second half: drop the never-iterated streams and wait for the other 100 teardowns.
        // Each signal follows its stream's joined scan and retry tasks, so once all 200 are in, the
        // sink's record is final: the counts below can no longer grow.
        neverIterated.removeAll()
        for _ in 0..<Self.streamsPerHalf { _ = await exits.next() }
        #expect(live.count == 0,
                "no base subscription stays live once the dropped half is released (live now: \(live.count))")
        #expect(sink.lookupFailures(sourceID: drawer, attempt: 1) == streamCount,
                "every stream's source scan fails once while the streams are open")

        let abandoned = sink.abandonments()
        #expect(abandoned.count == streamCount,
                "each stream that had a pending source reports it abandoned exactly once (abandoned: \(abandoned.count))")
        #expect(abandoned.allSatisfy { $0.table == "kg_facts" && $0.sourceID == drawer && $0.attempts >= 1 },
                "every abandonment names the pending source with at least one failed scan")
        let lateFailures = sink.lookupFailuresAfterLastAbandonment()
        #expect(lateFailures == 0,
                "no lookup failure is recorded after the last abandonment (\(lateFailures) recorded)")
    }
}
