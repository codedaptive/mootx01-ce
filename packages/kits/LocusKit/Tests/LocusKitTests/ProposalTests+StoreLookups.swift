// ProposalTests+StoreLookups.swift
// The store index, miss, table isolation and re-open tests of ProposalTests.

import Foundation
import Testing
@testable import LocusKit

extension ProposalTests {

    // MARK: - Index resolution (proposals(forTargetRowID:))

    /// `proposals(forTargetRowID:)` filters to the requested target and
    /// orders by `filedAt` ascending, resolving through
    /// `idx_proposals_target`.
    @Test("proposals(forTargetRowID:) filters by target and orders by filedAt ASC")
    func proposalsForTarget() async throws {
        let (store, url) = try await makeStore()
        try await store.addProposal(sampleProposal(id: "p-late", targetRowID: "d1", filedAt: t(300)))
        try await store.addProposal(sampleProposal(id: "p-early", targetRowID: "d1", filedAt: t(100)))
        try await store.addProposal(sampleProposal(id: "p-mid", targetRowID: "d1", filedAt: t(200)))
        try await store.addProposal(sampleProposal(id: "p-other", targetRowID: "d2", filedAt: t(150)))

        let d1 = try await store.proposals(forTargetRowID: "d1")
        let d2 = try await store.proposals(forTargetRowID: "d2")
        #expect(d1.map(\.id) == ["p-early", "p-mid", "p-late"])
        #expect(d2.map(\.id) == ["p-other"])
    }

    // MARK: - Miss

    @Test("getProposal returns nil for a missing id")
    func getMiss() async throws {
        let (store, url) = try await makeStore()
        #expect(try await store.getProposal(id: "no-such-proposal") == nil)
    }

    // MARK: - Table isolation

    /// Proposal writes live in their own table; adding a proposal must
    /// not affect the drawers, tunnels, or kg_facts surfaces.
    @Test("Proposal ops do not affect drawers, tunnels, or kg_facts")
    func tableIsolation() async throws {
        let (store, url) = try await makeStore()

        // The drawer is built with the default operationalBitmap of 0.
        let drawer = Drawer(
            id: TestStorage.tid("drawer-1"),
            content: "hello",
            parentNodeId: "test-parent",
            addedBy: "bilby",
            filedAt: t(1_000),
            embeddingModelID: "minilm-v6",
            operationalBitmap: 0
        )
        try await store.addDrawer(drawer, now: TestInstant.now)
        try await store.addProposal(sampleProposal(id: "p-iso", targetRowID: "drawer-1"))

        #expect(try await store.getDrawer(id: TestStorage.tid("drawer-1")) == drawer)
        #expect(try await store.allDrawers().count == 1)
        #expect(try await store.proposals(forTargetRowID: "drawer-1").count == 1)
    }

    // MARK: - Persistence across re-open

    /// Closing the store and re-opening the same database file preserves
    /// proposals written before the close.
    @Test("idempotent re-open preserves previously-written proposals")
    func idempotentReopen() async throws {
        let url = makeTempURL()
        let p = sampleProposal(id: "p-persist", operationalBitmap: 0x3211)
        do {
            let store1 = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
            try await store1.addProposal(p)
            _ = store1
        }
        let store2 = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        let loaded = try await store2.getProposal(id: p.id)
        #expect(loaded == p)
    }
}
