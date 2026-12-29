// DerivationObserverFailureTests.swift
//
// K-357: the derivation observer reports its failures instead of swallowing them.
// An authorizer error withholds the observed change and is reported once.
// A failed source-indexed retraction scan is reported and retried; a source
// still pending when the stream ends is reported abandoned once, and one whose
// retry succeeded is not. An uppercase source id retracts its facts. An
// inbound delete whose authorizer errors throws and keeps the row.

import Foundation
import Testing
@testable import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

// The retraction tests are in DerivationObserverFailureTests+Retraction.swift; the storage, recorder,
// access switch and cursor helpers are in DerivationObserverFailureTestsSupport.swift.

@Suite("Derivation observer failures are reported, not swallowed")
struct DerivationObserverFailureTests {

    @Test func observedDeleteIsBodyFree() async throws {
        let s = try await storage()
        let gate = DerivationSyncStorage(wrapping: s, sourceAccess: { _, _ in true })
        let drawer = try await source(s, tier: 0)
        let factID = try await insertFact(s, source: drawer)
        let cursor = ObserverEventCursor(gate.observer.observe(table: "kg_facts", events: [.insert, .update, .delete]))

        let deleted = try await s.rowStore.delete(table: "kg_facts", where: factPredicate(factID))
        #expect(deleted == 1)
        let event = try #require(await cursor.next(within: .seconds(2)), "the deleted fact is observed")
        #expect(event.table == "kg_facts")
        #expect(event.event == .delete)
        #expect(event.rowKey == factID)
        #expect(event.values == nil, "observed deletes must not retain the deleted row body")
    }

    @Test func authorizerErrorOnUpdateIsWithheldAndReported() async throws {
        let s = try await storage()
        let access = SourceAccessSwitch(.allow(true))
        let reports = ObserverFailureRecorder()
        let gate = DerivationSyncStorage(wrapping: s,
            sourceAccess: { _, _ in try await access.check() },
            reportFailure: { reports.record($0) })
        let drawer = try await source(s, tier: 0)
        let factID = try await insertFact(s, source: drawer)
        let cursor = ObserverEventCursor(gate.observer.observe(table: "kg_facts", events: [.insert, .update, .delete]))

        // The authorizer throws while the observer evaluates this update.
        await access.setMode(.fail)
        _ = try await s.rowStore.update(table: "kg_facts", values: ["payload": .text("v1")],
                                        where: factPredicate(factID))
        // Clear the fault only after the observer has reported the throw, so the
        // faulted change is evaluated under the fault.
        let reported = await waitUntil(within: .seconds(2)) { reports.failures.count == 1 }
        #expect(reported, "the thrown authorizer is reported")

        await access.setMode(.allow(true))
        _ = try await s.rowStore.update(table: "kg_facts", values: ["payload": .text("v2")],
                                        where: factPredicate(factID))
        let event = try #require(await cursor.next(within: .seconds(2)), "the cleared update is observed")
        #expect(event.event == .update, "the withheld update is not turned into a delete")
        #expect(event.rowKey == factID)
        #expect(event.values?["payload"] == .text("v2"), "the first observed update must be permitted v2, not withheld v1")

        let failures = reports.failures
        #expect(failures.count == 1, "exactly one failure is reported")
        let errors = failures.authorizerErrors
        #expect(errors.count == 1)
        #expect(errors.first?.table == "kg_facts")
        #expect(errors.first?.rowKey == factID)
        #expect(errors.first?.event == .update)
    }

    @Test func authorizerErrorOnInboundDeleteFails() async throws {
        let s = try await storage()
        let access = SourceAccessSwitch(.allow(true))
        let reports = ObserverFailureRecorder()
        let gate = DerivationSyncStorage(wrapping: s,
            sourceAccess: { _, _ in try await access.check() },
            reportFailure: { reports.record($0) })
        let drawer = try await source(s, tier: 0)
        let factID = try await insertFact(s, source: drawer)
        let predicate = factPredicate(factID)

        await access.setMode(.fail)
        await #expect(throws: (any Error).self) {
            _ = try await gate.rowStore.deleteSync(table: "kg_facts", where: predicate)
        }
        #expect(try await s.rowStore.count(table: "kg_facts", where: predicate) == 1,
                "the row survives the failed delete")
    }
}
