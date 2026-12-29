// TunnelExpungeFollowupsTests+TunnelStamp.swift
//
// The tunnel-stamp part of TunnelExpungeFollowupsTests: every tunnel writer stamps through the one helper.

import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

extension TunnelExpungeFollowupsTests {

    /// A drawer whose bits 6-11 hold the off-tier raw `raw`.
    private func offTier(_ store: DrawerStore, _ storage: any Storage, raw: Int64,
                         lineage: UUID = UUID()) async throws -> String {
        let d = drawer(content: "off-tier \(raw)", lineage: lineage)
        try await store.addDrawer(d, now: now)
        try await overwrite(storage, d.id, ["adjectiveBitmap": .bitmap(raw << 6)])
        return d.id
    }

    private func tier(_ store: DrawerStore, _ id: String) async throws -> Int64 {
        let t = try #require(try await store.getTunnel(id: id), "\(id): no tunnel")
        return t.adjectiveBitmap >> 6 & 63
    }

    /// Every tunnel writer stamps through `stampedTunnel` (LOCUSKIT_SPEC §
    /// FACT_SOURCE_REGRADE, Receiver, The local tunnel writers). Each
    /// writer files a tunnel to an endpoint at off-tier raw 20, which only the
    /// helper reads up to restricted, so a writer that stamps its own tier
    /// would write normal or none.
    @Test("every tunnel writer stamps through the one helper: the cascade, the capture batch, consolidation, fold-in and the restamp")
    func everyTunnelWriterStampsThroughTheHelper() async throws {
        // The supersession cascade (`addDrawer`).
        do {
            let url = TestStorage.tempURL()
            let storage = TestStorage.sqlite(url)
            let store = try await DrawerStore(storage: storage, now: now)
            let lineage = UUID()
            let v1 = try await offTier(store, storage, raw: 20, lineage: lineage)
            let v2 = drawer(content: "the next version", lineage: lineage)
            try await store.addDrawer(v2, now: now)
            #expect(try await tier(store, "supersedes:\(v2.id):\(v1)") == 32, "cascade")
        }
        // The capture batch (`insertCaptureBatch`).
        do {
            let url = TestStorage.tempURL()
            let storage = TestStorage.sqlite(url)
            let store = try await DrawerStore(storage: storage, now: now)
            let lineage = UUID()
            let v1 = try await offTier(store, storage, raw: 20, lineage: lineage)
            let v2 = drawer(content: "the batch version", lineage: lineage)
            try await store.insertCaptureBatch([v2], now: now)
            #expect(try await tier(store, "supersedes:\(v2.id):\(v1)") == 32, "capture batch")
        }
        // Consolidation followed by fold-in: one off-tier constituent, a
        // normal vague item regenerated in the same lineage.
        do {
            let url = TestStorage.tempURL()
            let storage = TestStorage.sqlite(url)
            let store = try await DrawerStore(storage: storage, now: now)
            let odd = try await offTier(store, storage, raw: 20)
            let (c2, c3) = (drawer(), drawer())
            try await store.addDrawer(c2, now: now)
            try await store.addDrawer(c3, now: now)
            let vague = drawer(content: "vague cluster", operational: DrawerFeatureFlags.isVague.rawValue)
            try await store.consolidateTransactionally(vagueDrawer: vague, constituentIDs: [odd, c2.id, c3.id],
                                                       addedBy: "test-agent", now: now)
            #expect(try await tier(store, "_consolidated_from:\(vague.id):\(odd)") == 32, "consolidation")
            #expect(try await tier(store, "_consolidated_from:\(vague.id):\(c2.id)") == 0, "consolidation control")

            let late = try await offTier(store, storage, raw: 20)
            let v2 = drawer(content: "enlarged vague cluster", operational: DrawerFeatureFlags.isVague.rawValue,
                            lineage: vague.lineageID)
            try await store.foldInTransactionally(vagueV2: v2, priorVagueID: vague.id,
                                                  enlargedConstituentIDs: [odd, c2.id, c3.id, late],
                                                  addedBy: "test-agent", now: now)
            #expect(try await tier(store, "_consolidated_from:\(v2.id):\(late)") == 32, "fold-in new constituent")
        }
        // The transactional fold-in: the supersedes tunnel takes the prior
        // vague item's higher tier, not v2's, and the off-tier constituent
        // is read up.
        do {
            let url = TestStorage.tempURL()
            let storage = TestStorage.sqlite(url)
            let store = try await DrawerStore(storage: storage, now: now)
            let odd = try await offTier(store, storage, raw: 20)
            let (c2, c3) = (drawer(), drawer())
            try await store.addDrawer(c2, now: now)
            try await store.addDrawer(c3, now: now)
            let lineage = UUID()
            let prior = drawer(content: "prior vague", adjective: 48 << 6,
                               operational: DrawerFeatureFlags.isVague.rawValue, lineage: lineage)
            try await store.addDrawer(prior, now: now)
            let v2 = drawer(content: "vague v2", operational: DrawerFeatureFlags.isVague.rawValue, lineage: lineage)
            try await store.foldInTransactionally(vagueV2: v2, priorVagueID: prior.id,
                                                  enlargedConstituentIDs: [odd, c2.id, c3.id],
                                                  addedBy: "test-agent", now: now)
            #expect(try await tier(store, "supersedes:\(v2.id):\(prior.id)") == 48, "fold-in supersedes")
            #expect(try await tier(store, "_consolidated_from:\(v2.id):\(odd)") == 32, "fold-in constituent")
        }
        // The restamp keeps the endpoints' tier as its floor.
        do {
            let url = TestStorage.tempURL()
            let storage = TestStorage.sqlite(url)
            let store = try await DrawerStore(storage: storage, now: now)
            let odd = try await offTier(store, storage, raw: 20)
            try await store.addTunnel(Tunnel(id: "restamped-floor", sourceWing: "w", sourceRoom: "r",
                targetWing: "w", targetRoom: "r2", targetDrawerId: odd, label: "references",
                addedBy: "test-agent", filedAt: now))
            try await store.updateTunnelAdjBitmap(id: "restamped-floor", adjBitmap: 16 << 6)
            #expect(try await tier(store, "restamped-floor") == 32, "restamp")
            // ...and the tunnel's own stored tier: a room-level secret tunnel stays secret.
            try await store.addTunnel(Tunnel(id: "restamped-secret", sourceWing: "w", sourceRoom: "r",
                targetWing: "w", targetRoom: "r2", label: "references", adjectiveBitmap: 48 << 6,
                addedBy: "test-agent", filedAt: now))
            try await store.updateTunnelAdjBitmap(id: "restamped-secret", adjBitmap: 16 << 6)
            #expect(try await tier(store, "restamped-secret") == 48, "restamp keeps the stored tier")
            // A public restamp the stored-tier floor makes secret is the I-22
            // pair: refused, nothing written.
            do {
                try await store.updateTunnelAdjBitmap(id: "restamped-secret", adjBitmap: 32 << 12)
                Issue.record("a public restamp of a secret tunnel was admitted")
            } catch LocusKitError.invalidContent(let detail) {
                #expect(detail.contains("adjectiveBitmap") && detail.contains("I-22"), "names the field: \(detail)")
            }
            #expect(try await store.getTunnel(id: "restamped-secret")?.adjectiveBitmap == 48 << 6, "kept")
        }
    }
}
