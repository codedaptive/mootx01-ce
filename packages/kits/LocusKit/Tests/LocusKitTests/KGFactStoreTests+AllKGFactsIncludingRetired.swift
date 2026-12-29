// KGFactStoreTests+AllKGFactsIncludingRetired.swift
// KGFactStoreTests: allKGFactsIncludingRetired returns every lifecycle state, ordered by filedAt.

import Foundation
import SQLite3
import Testing
import SubstrateTypes
@testable import LocusKit

extension KGFactStoreTests {
    // MARK: - allKGFactsIncludingRetired
    //
    // DrawerStore is a concrete actor with no protocol-extension default that
    // could silently return empty, so these tests check that each read returns
    // the real rows.

    /// Empty estate returns empty array — a genuinely-empty estate is valid.
    @Test("allKGFactsIncludingRetired — empty estate returns empty")
    func allKGFactsIncludingRetiredEmptyEstate() async throws {
        let (store, url) = try await makeStore()
        let result = try await store.allKGFactsIncludingRetired()
        #expect(result.isEmpty)
    }

    /// Active facts (RowState Cluster A) appear in the timeline.
    @Test("allKGFactsIncludingRetired — active facts are visible")
    func allKGFactsIncludingRetiredIncludesActiveFacts() async throws {
        let (store, url) = try await makeStore()
        try await store.addKGFact(sampleFact(id: "f-active", subject: "alice"))
        let result = try await store.allKGFactsIncludingRetired()
        #expect(result.count == 1)
        #expect(result[0].subject == "alice")
    }

    /// Retired (withdrawn) facts appear in the timeline but NOT in the
    /// active-only `allKGFacts()`. This is the core contract of the
    /// timeline path: it must include every lifecycle state.
    @Test("allKGFactsIncludingRetired — includes retired facts excluded from allKGFacts")
    func allKGFactsIncludingRetiredIncludesRetiredFacts() async throws {
        let (store, url) = try await makeStore()
        try await store.addKGFact(sampleFact(id: "f-retired", subject: "bob"))
        try await store.withdrawKGFact(id: "f-retired", changedBy: "test-actor", reason: nil, now: Date(timeIntervalSince1970: 1_700_000_000))

        // Active-only scan must exclude the withdrawn fact.
        let active = try await store.allKGFacts()
        #expect(active.isEmpty, "withdrawn fact must not appear in active-only scan")

        // Full timeline must include it.
        let timeline = try await store.allKGFactsIncludingRetired()
        #expect(timeline.count == 1)
        #expect(timeline[0].subject == "bob")
    }

    /// Mixed estate (one active + one retired) returns both rows ordered
    /// by filedAt ascending.
    @Test("allKGFactsIncludingRetired — mixed estate returns both, filedAt ASC")
    func allKGFactsIncludingRetiredMixedEstate() async throws {
        let (store, url) = try await makeStore()
        try await store.addKGFact(sampleFact(id: "f-a", subject: "carol", filedAt: t(1_700_000_000)))
        try await store.addKGFact(sampleFact(id: "f-r", subject: "eve", filedAt: t(1_700_000_001)))
        try await store.withdrawKGFact(id: "f-r", changedBy: "test-actor", reason: nil, now: Date(timeIntervalSince1970: 1_700_000_001))

        let timeline = try await store.allKGFactsIncludingRetired()
        #expect(timeline.count == 2)
        // filedAt ascending: carol (earlier) before eve (later).
        #expect(timeline[0].subject == "carol")
        #expect(timeline[1].subject == "eve")
    }
}
