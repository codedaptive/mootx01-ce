// FoldInParityTests+SupersedeAudit.swift
// FoldInParityTests: R-222, the fold-in supersede audit and tunnels carry the fold-in reason, actor and now.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension FoldInParityTests {
    // MARK: R-222: the fold-in supersede audit carries the fold-in reason, actor and now

    @Test("fold-in supersede audit carries the fold-in reason, actor and now", arguments: ["InMemory", "SQLite"])
    func foldInSupersedeAuditCarriesFoldInReasonActorAndNow(_ backend: String) async throws {
        // The store opens at T0; v1 is filed at T0, v2 at T1, the fold-in runs at T2. All three are distinct seconds.
        let t0 = Date(timeIntervalSince1970: 1_700_000_000)
        let t1 = Date(timeIntervalSince1970: 1_700_000_100)
        let t2 = Date(timeIntervalSince1970: 1_700_000_200)
        let base = storage(backend)
        // The injected clock starts at T0, so every audit stamp below is deterministic.
        let store = try await DrawerStore(storage: base,
                                          hlc: HLCGenerator(nodeID: 7, lastPhysical: EpochMillis.from(t0)), now: t0)
        // A fixed lineage with hex letters, so the uppercase check bites: a random UUID may carry no letters.
        let lineage = UUID(uuidString: "1A2B3C4D-5E6F-4A7B-8C9D-0E1F2A3B4C5D")!
        let prior = Drawer(id: UUID().uuidString, content: "prior vague summary", parentNodeId: "fold-in-room",
                           addedBy: "fold-in-actor", filedAt: t0, embeddingModelID: "minilm-v6",
                           operationalBitmap: DrawerFeatureFlags.isVague.rawValue, lineageID: lineage)
        try await store.addDrawer(prior, now: t0)
        var constituentIDs: [String] = []
        for index in 1...3 {
            let constituent = Drawer(id: UUID().uuidString, content: "constituent \(index)",
                                     parentNodeId: "fold-in-room", addedBy: "fold-in-actor",
                                     filedAt: t0, embeddingModelID: "minilm-v6")
            try await store.addDrawer(constituent, now: t0)
            constituentIDs.append(constituent.id)
        }
        let v2 = Drawer(id: UUID().uuidString, content: "enlarged vague summary", parentNodeId: "fold-in-room",
                        addedBy: "v2-author", filedAt: t1, embeddingModelID: "minilm-v6",
                        operationalBitmap: DrawerFeatureFlags.isVague.rawValue, lineageID: prior.lineageID)
        try await store.foldInTransactionally(vagueV2: v2, priorVagueID: prior.id,
                                              enlargedConstituentIDs: constituentIDs,
                                              addedBy: "fold-caller", now: t2)

        let priorRow = try #require(UUID(uuidString: prior.id))
        let v2Row = try #require(UUID(uuidString: v2.id))
        let supersedes = try await base.auditLog.eventsForRow(priorRow)
            .filter { $0.verb == RowVerb.supersede.rawValue }
        #expect(supersedes.count == 1, "\(backend): the prior must carry one supersede audit row; got \(supersedes.count)")
        if let event = supersedes.first {
            #expect(event.reason == "fold-in reconsolidation, vague lineage 1A2B3C4D-5E6F-4A7B-8C9D-0E1F2A3B4C5D",
                    "\(backend): the supersede reason must name the fold-in and the uppercase lineage; got \(event.reason ?? "nil")")
            #expect(event.actor == "fold-caller",
                    "\(backend): the supersede actor must be the fold-in caller; got \(event.actor)")
            #expect(event.hlc.physicalTime == EpochMillis.from(t2),
                    "\(backend): the supersede tick must carry the fold-in now (T2); got \(event.hlc.physicalTime)")
        }
        // v2's genesis row: the stamp is the fold-in now. The actor stays v2's addedBy in Swift today.
        let genesis = try await base.auditLog.eventsForRow(v2Row)
        #expect(genesis.count == 1, "\(backend): v2 must carry one genesis audit row; got \(genesis.count)")
        if let genesisEvent = genesis.first {
            #expect(genesisEvent.hlc.physicalTime == EpochMillis.from(t2),
                    "\(backend): v2's genesis tick must carry the fold-in now (T2); got \(genesisEvent.hlc.physicalTime)")
            #expect(genesisEvent.actor == "v2-author",
                    "\(backend): v2's genesis actor must stay v2's addedBy; got \(genesisEvent.actor)")
        }
        // R-258 item 3: the supersedes tunnel names the call, not v2's addedBy and filedAt.
        let supersedesTunnels = try await store.allTunnels().filter {
            $0.kind == .supersedes && $0.sourceDrawerId == v2.id
        }
        #expect(supersedesTunnels.count == 1,
                "\(backend): v2 must carry one supersedes tunnel; got \(supersedesTunnels.count)")
        if let tunnel = supersedesTunnels.first {
            #expect(tunnel.addedBy == "fold-caller",
                    "\(backend): the supersedes tunnel's actor must be the fold-in caller; got \(tunnel.addedBy)")
            #expect(tunnel.filedAt == t2,
                    "\(backend): the supersedes tunnel's filed time must be the fold-in now (T2); got \(tunnel.filedAt)")
        }
    }

    @Test(arguments: ["InMemory", "SQLite"])
    func foldInSupersedesLineageSibling(_ backend: String) async throws {
        let t0 = Date(timeIntervalSince1970: 1_700_000_000)
        let t1 = Date(timeIntervalSince1970: 1_700_000_100)
        let t2 = Date(timeIntervalSince1970: 1_700_000_200)
        let base = storage(backend)
        let store = try await DrawerStore(storage: base,
            hlc: HLCGenerator(nodeID: 7, lastPhysical: EpochMillis.from(t0)), now: t0)
        // A fixed lineage with hex letters, so the uppercase check bites: a random UUID may carry no letters.
        let lineage = UUID(uuidString: "2B3C4D5E-6F7A-4B8C-9D0E-1F2A3B4C5D6E")!
        let prior = Drawer(id: UUID().uuidString, content: "accepted vague prior", parentNodeId: "fold-in-room",
                          addedBy: "prior-author", filedAt: t0, embeddingModelID: "minilm-v6",
                          operationalBitmap: DrawerFeatureFlags.isVague.rawValue, lineageID: lineage)
        try await store.addDrawer(prior, now: t0)
        try await setState(.accepted, drawer: prior, storage: base)
        let sibling = Drawer(id: UUID().uuidString, content: "active vague sibling", parentNodeId: "fold-in-room",
                            addedBy: "sibling-author", filedAt: t0, embeddingModelID: "minilm-v6",
                            operationalBitmap: DrawerFeatureFlags.isVague.rawValue, lineageID: prior.lineageID)
        try await store.addDrawer(sibling, now: t0)
        var constituentIDs: [String] = []
        for index in 1...3 {
            let constituent = Drawer(id: UUID().uuidString, content: "constituent \(index)",
                                     parentNodeId: "fold-in-room", addedBy: "fold-in-actor", filedAt: t0,
                                     embeddingModelID: "minilm-v6")
            try await store.addDrawer(constituent, now: t0)
            constituentIDs.append(constituent.id)
        }
        // The call owns fold-in flip attribution, independently of v2's actor and filed time.
        let v2 = Drawer(id: UUID().uuidString, content: "enlarged vague summary", parentNodeId: "fold-in-room",
                        addedBy: "v2-author", filedAt: t1, embeddingModelID: "minilm-v6",
                        operationalBitmap: DrawerFeatureFlags.isVague.rawValue, lineageID: prior.lineageID)
        try await store.foldInTransactionally(vagueV2: v2, priorVagueID: prior.id,
            enlargedConstituentIDs: constituentIDs, addedBy: "fold-caller", now: t2)
        let drawers = try await store.allDrawers()
        #expect(drawers.first { $0.id == prior.id }?.state == .superseded)
        #expect(drawers.first { $0.id == sibling.id }?.state == .superseded)
        let tunnels = try await store.activeTunnels(kinds: [.supersedes], touching: [v2.id], direction: .outgoing)
        #expect(tunnels.count == 2)
        #expect(Set(tunnels.map(\.id)) == Set(["supersedes:\(v2.id):\(prior.id)", "supersedes:\(v2.id):\(sibling.id)"]))
        #expect(tunnels.allSatisfy { $0.addedBy == "fold-caller" && $0.filedAt == t2 })
        let events = try await base.auditLog.eventsForRow(try #require(UUID(uuidString: sibling.id)))
            .filter { $0.verb == RowVerb.supersede.rawValue }
        #expect(events.count == 1)
        if let event = events.first {
            #expect(event.reason?.hasPrefix("fold-in reconsolidation, vague lineage ") == true)
            #expect(event.reason == "fold-in reconsolidation, vague lineage 2B3C4D5E-6F7A-4B8C-9D0E-1F2A3B4C5D6E")
            #expect(event.actor == "fold-caller")
            #expect(event.hlc.physicalTime == EpochMillis.from(t2))
        }
    }

    @Test("an ordinary cascade's supersedes tunnel keeps the successor's actor and filed time",
          arguments: ["InMemory", "SQLite"])
    func cascadeSupersedesTunnelKeepsSuccessorActorAndFiledAt(_ backend: String) async throws {
        let t0 = Date(timeIntervalSince1970: 1_700_000_000)
        let t1 = Date(timeIntervalSince1970: 1_700_000_100)
        let t2 = Date(timeIntervalSince1970: 1_700_000_200)
        let base = storage(backend)
        let store = try await DrawerStore(storage: base,
                                          hlc: HLCGenerator(nodeID: 7, lastPhysical: EpochMillis.from(t0)), now: t0)
        let prior = Drawer(id: UUID().uuidString, content: "prior summary", parentNodeId: "fold-in-room",
                           addedBy: "fold-in-actor", filedAt: t0, embeddingModelID: "minilm-v6")
        try await store.addDrawer(prior, now: t0)
        let successor = Drawer(id: UUID().uuidString, content: "successor summary", parentNodeId: "fold-in-room",
                               addedBy: "successor-author", filedAt: t1, embeddingModelID: "minilm-v6")
        // The drawer carries its own filedAt (T1); the call's now (T2) differs, so a cascade
        // that stamped `now` onto its supersedes tunnel would file it at T2 and fail below.
        _ = try await store.captureDrawer(DrawerStore.CaptureInput(drawer: successor, priorID: prior.id), now: t2)
        let supersedes = try await store.allTunnels().filter { $0.kind == .supersedes }
        #expect(supersedes.count == 1, "\(backend): the cascade must write one supersedes tunnel; got \(supersedes.count)")
        let tunnel = try #require(supersedes.first)
        #expect(tunnel.sourceDrawerId == successor.id, "\(backend): the tunnel must leave the successor")
        #expect(tunnel.targetDrawerId == prior.id, "\(backend): the tunnel must point at the predecessor")
        #expect(tunnel.addedBy == "successor-author",
                "\(backend): the cascade tunnel's actor must be the successor's addedBy; got \(tunnel.addedBy)")
        #expect(tunnel.filedAt == t1,
                "\(backend): the cascade tunnel's filed time must be the successor's filedAt (T1); got \(tunnel.filedAt)")
    }
}
