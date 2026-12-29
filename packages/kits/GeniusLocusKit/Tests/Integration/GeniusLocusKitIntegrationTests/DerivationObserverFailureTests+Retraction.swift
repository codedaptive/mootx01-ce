import Foundation
import Testing
@testable import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

// DerivationObserverFailureTests: a failed retraction scan reported and retried, a pending source
// reported abandoned when the stream ends, and an uppercase source id retracting its fact.

extension DerivationObserverFailureTests {

    @Test func failedRetractionLookupIsReportedAndRetried() async throws {
        let s = try await storage()
        let access = SourceAccessSwitch(.allow(true))
        let reports = ObserverFailureRecorder()
        let (ended, endSignal) = AsyncStream<Void>.makeStream()
        let gate = DerivationSyncStorage(wrapping: s,
            sourceAccess: { _, _ in try await access.check() },
            reportFailure: { reports.record($0) },
            observerDidEnd: { endSignal.finish() })
        // Tier 16 gets past the tier check, so the source's access is consulted.
        let drawer = try await source(s, tier: 16)
        let factID = try await insertFact(s, source: drawer)
        let cursor = ObserverEventCursor(gate.observer.observe(table: "kg_facts", events: [.insert, .update, .delete]))

        // The source's retraction scan now fails inside the authorizer.
        await access.setMode(.fail)
        try await editSource(s, drawer)
        let reported = await waitUntil(within: .seconds(2)) {
            reports.failures.retractionLookupFailures.contains {
                $0.table == "kg_facts" && $0.sourceID == drawer && $0.attempt == 1
            }
        }
        #expect(reported, "the failed scan is reported with attempt 1")

        // Access is now denied. The retry scheduled for the failed scan must retract the fact.
        await access.setMode(.allow(false))
        let change = try #require(await cursor.next(within: .seconds(2)), "the retry retracts the fact")
        #expect(change.event == .delete)
        #expect(change.rowKey == factID)

        // The retry succeeded, so the source is no longer pending when the stream ends.
        await cursor.end()
        for await _ in ended {}
        #expect(reports.failures.retractionAbandonments.isEmpty,
                "a source whose retry retracted is not reported abandoned")
    }

    @Test func pendingRetractionIsReportedAsAbandonedWhenTheStreamEnds() async throws {
        let s = try await storage()
        let access = SourceAccessSwitch(.allow(true))
        let reports = ObserverFailureRecorder()
        let (ended, endSignal) = AsyncStream<Void>.makeStream()
        let gate = DerivationSyncStorage(wrapping: s,
            sourceAccess: { _, _ in try await access.check() },
            reportFailure: { reports.record($0) },
            observerDidEnd: { endSignal.finish() })
        // Tier 16 gets past the tier check, so the source's access is consulted.
        let drawer = try await source(s, tier: 16)
        _ = try await insertFact(s, source: drawer)
        let cursor = ObserverEventCursor(gate.observer.observe(table: "kg_facts", events: [.insert, .update, .delete]))

        // The scan fails, so the source is pending.
        await access.setMode(.fail)
        try await editSource(s, drawer)
        let failed = await waitUntil(within: .seconds(2)) {
            reports.failures.retractionLookupFailures.contains {
                $0.table == "kg_facts" && $0.sourceID == drawer && $0.attempt == 1
            }
        }
        #expect(failed, "the failed scan is reported with attempt 1")

        // The consumer leaves while the source is still pending.
        await cursor.end()
        let reported = await waitUntil(within: .seconds(2)) {
            !reports.failures.retractionAbandonments.isEmpty
        }
        #expect(reported, "a source still pending when the stream ends is reported abandoned")
        // Join cleanup before checking that abandonment was reported exactly once.
        for await _ in ended {}
        let abandoned = reports.failures.retractionAbandonments
        #expect(abandoned.count == 1, "the pending source is reported once")
        #expect(abandoned.first?.table == "kg_facts")
        #expect(abandoned.first?.sourceID == drawer)
        #expect((abandoned.first?.attempts ?? 0) >= 1, "attempts counts the failed scans")
    }

    @Test func uppercaseSourceIDRetracts() async throws {
        let s = try await storage()
        let access = SourceAccessSwitch(.allow(true))
        let reports = ObserverFailureRecorder()
        let gate = DerivationSyncStorage(wrapping: s,
            sourceAccess: { _, _ in try await access.check() },
            reportFailure: { reports.record($0) })
        let drawer = try await source(s, tier: 0, uppercase: true)
        let factID = try await insertFact(s, source: drawer)
        await access.setMode(.allow(false))
        let cursor = ObserverEventCursor(gate.observer.observe(table: "kg_facts", events: [.insert, .update, .delete]))

        try await editSource(s, drawer)
        let change = try #require(await cursor.next(within: .seconds(2)),
                                  "the update of the uppercase source retracts its fact")
        #expect(change.event == .delete)
        #expect(change.rowKey == factID)
        #expect(reports.failures.isEmpty, "a denial is not a failure")
    }
}
