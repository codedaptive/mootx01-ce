// KGFactStoreTests+KGActiveFilter.swift
// KGFactStoreTests: the KG-active filter equals RowState Cluster-A, estate-wide and per drawer.

import Foundation
import SQLite3
import Testing
import SubstrateTypes
@testable import LocusKit

extension KGFactStoreTests {
    // MARK: - KG-active filter == RowState Cluster-A (single-source-of-truth gate)
    //
    // The KG-fact "active" filter (allKGFacts / kgFacts(forDrawerID:)) must
    // derive "active" from the declared RowState Cluster-A set
    // (`DeclaredStateRaws.currentlyBelieved`, raws 0-3). These run against the
    // SQLite-backed store, so they exercise the real SQL/storage predicate
    // path, proving the persisted filter and the automaton agree.

    /// File one fact in every defined RowState and assert the active set
    /// returned by `allKGFacts()` is exactly the RowState Cluster-A states
    /// {active, pending, contested, accepted}; every retired B/C state is
    /// excluded.
    @Test("allKGFacts active set == RowState Cluster-A across all ten defined states")
    func allKGFactsActiveSetEqualsClusterA() async throws {
        let (store, url) = try await makeStore()

        // One fact per defined state; bits 0–5 of adjectiveBitmap carry the raw.
        for state in RowState.allCases {
            try await store.addKGFact(sampleFact(
                id: "f-\(state.rawValue)",
                subject: "s-\(state.rawValue)",
                adjectiveBitmap: Int64(state.rawValue),
                filedAt: t(1_700_000_000 + Double(state.rawValue))))
        }

        let activeIDs = Set(try await store.allKGFacts().map(\.id))
        let expected = Set(RowState.allCases
            .filter { $0.isActiveCluster }
            .map { "f-\($0.rawValue)" })

        #expect(activeIDs == expected)
        #expect(activeIDs == ["f-0", "f-1", "f-2", "f-3"])
        // The four Cluster-A states are present; every retired state absent.
        for state in RowState.allCases {
            let present = activeIDs.contains("f-\(state.rawValue)")
            #expect(present == state.isActiveCluster,
                    "state \(state) (raw \(state.rawValue)) active-membership must match Cluster-A")
        }
    }

    /// The per-drawer active filter agrees with the estate-wide active
    /// filter on the same data: both derive from RowState Cluster-A, so
    /// `kgFacts(forDrawerID:)` and `allKGFacts()` return the same active
    /// rows for a single-drawer estate.
    @Test("kgFacts(forDrawerID:) and allKGFacts agree on the active set")
    func perDrawerAndEstateActiveFiltersAgree() async throws {
        let (store, url) = try await makeStore()

        for state in RowState.allCases {
            try await store.addKGFact(sampleFact(
                id: "f-\(state.rawValue)",
                sourceDrawerID: "d1",
                adjectiveBitmap: Int64(state.rawValue),
                filedAt: t(1_700_000_000 + Double(state.rawValue))))
        }

        let perDrawer = Set(try await store.kgFacts(forDrawerID: TestStorage.tid("d1")).map(\.id))
        let estate = Set(try await store.allKGFacts().map(\.id))
        #expect(perDrawer == estate)
        #expect(perDrawer == ["f-0", "f-1", "f-2", "f-3"])
    }
}
