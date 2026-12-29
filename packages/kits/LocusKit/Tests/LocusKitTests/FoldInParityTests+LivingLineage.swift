// FoldInParityTests+LivingLineage.swift
// FoldInParityTests: R-258 item 2, a consolidation never supersedes a lineage's living drawer.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension FoldInParityTests {
    // MARK: R-258 item 2: a consolidation never supersedes a lineage's living drawer

    private static let livingLineageRefusalText =
        "consolidation into a lineage that already holds a living drawer; fold-in is the only supersession of a vague item"

    /// Captures one drawer in `lineage` and sets it to `state` by a direct write.
    private func seedDrawer(in lineage: LineageID, state: State, estate: Estate, base: any Storage) async throws -> Drawer {
        let seeded = try await estate.capture(captureFrame("seeded drawer", lineageID: lineage), now: now)
        #expect(seeded.lineageID == lineage, "precondition: the seeded drawer must carry the lineage it was given")
        try await setState(state, drawer: seeded, storage: base)
        return seeded
    }

    /// The refusal must be an `invalidContent` with the ruled text, which names no id.
    private func expectLivingLineageRefusal(_ error: any Error, label: String) {
        guard let locusError = error as? LocusKitError, case .invalidContent(let reason) = locusError else {
            Issue.record("\(label): expected an invalidContent living-lineage refusal, got \(error)")
            return
        }
        #expect(reason == Self.livingLineageRefusalText,
                "\(label): the refusal text must be the ruled one; got \(reason)")
    }

    /// Consolidates a vague drawer into a lineage that holds one drawer in `state`, and checks the
    /// refusal. Nothing may be written: no vague drawer, no tunnel, no bit-21 mark, no flip of
    /// the living drawer, no audit row.
    private func consolidationIntoLivingLineageRefused(_ backend: String, state: State) async throws {
        let base = storage(backend)
        let estate = try await Estate.create(storage: base, owner: owner, now: now)
        let constituents = try await captureConstituents(estate)
        let lineage = UUID()
        let living = try await seedDrawer(in: lineage, state: state, estate: estate, base: base)
        let vague = makeVague(parentNodeId: constituents[0].parentNodeId, lineageID: lineage)
        let label = "\(backend) \(state)"
        let drawers = try await estate.allDrawers().sorted { $0.id < $1.id }
        let tunnels = try await estate.allTunnels().sorted { $0.id < $1.id }
        let audit = try await base.auditLog.count()
        do {
            try await estate.consolidateTransactionally(vagueDrawer: vague,
                                                        constituentIDs: constituents.map(\.id),
                                                        addedBy: "fold-in-actor", now: now)
            Issue.record("\(label): consolidation into a lineage holding a living drawer must be refused")
        } catch {
            expectLivingLineageRefusal(error, label: label)
        }
        #expect(try await estate._peekDrawer(id: vague.id) == nil, "\(label): the vague drawer must be absent")
        #expect(try await estate._peekDrawer(id: living.id)?.state == state,
                "\(label): the living drawer must keep its state; consolidation never supersedes")
        #expect(try await estate.allDrawers().sorted { $0.id < $1.id } == drawers,
                "\(label): drawer snapshot must not change")
        #expect(try await estate.allTunnels().sorted { $0.id < $1.id } == tunnels,
                "\(label): tunnel snapshot must not change")
        #expect(try await base.auditLog.count() == audit, "\(label): audit count must not change")
        for constituent in constituents {
            let stored = try await estate._peekDrawer(id: constituent.id)
            #expect(((stored?.operationalBitmap ?? 0) & DrawerFeatureFlags.representedByVague.rawValue) == 0,
                    "\(label): no constituent may carry bit 21")
        }
    }

    @Test("consolidation refuses a vague drawer filed into a lineage that holds an active drawer",
          arguments: ["InMemory", "SQLite"])
    func consolidationIntoLineageWithActiveDrawerIsRefused(_ backend: String) async throws {
        try await consolidationIntoLivingLineageRefused(backend, state: .active)
    }

    @Test("consolidation refuses a vague drawer filed into a lineage that holds a pending drawer",
          arguments: ["InMemory", "SQLite"])
    func consolidationIntoLineageWithPendingDrawerIsRefused(_ backend: String) async throws {
        try await consolidationIntoLivingLineageRefused(backend, state: .pending)
    }

    @Test("consolidation refuses a vague drawer filed into a lineage that holds a contested drawer",
          arguments: ["InMemory", "SQLite"])
    func consolidationIntoLineageWithContestedDrawerIsRefused(_ backend: String) async throws {
        try await consolidationIntoLivingLineageRefused(backend, state: .contested)
    }

    @Test("consolidation refuses a vague drawer filed into a lineage that holds an accepted drawer",
          arguments: ["InMemory", "SQLite"])
    func consolidationIntoLineageWithAcceptedDrawerIsRefused(_ backend: String) async throws {
        try await consolidationIntoLivingLineageRefused(backend, state: .accepted)
    }

    /// The living-lineage check runs before the constituent lookup, so a missing
    /// constituent id cannot turn the refusal into `drawerNotFound` (LOCUSKIT_SPEC
    /// § 5, Consolidation).
    @Test("consolidation refuses a vague drawer filed into a living lineage even when a constituent id is missing",
          arguments: ["InMemory", "SQLite"])
    func consolidationIntoLivingLineageWithMissingConstituentIsRefused(_ backend: String) async throws {
        let base = storage(backend)
        let estate = try await Estate.create(storage: base, owner: owner, now: now)
        let constituents = try await captureConstituents(estate)
        let lineage = UUID()
        let living = try await seedDrawer(in: lineage, state: .active, estate: estate, base: base)
        let vague = makeVague(parentNodeId: constituents[0].parentNodeId, lineageID: lineage)
        let constituentIDs = constituents.map(\.id) + [UUID().uuidString]
        let label = "\(backend) missing constituent"
        let drawers = try await estate.allDrawers().sorted { $0.id < $1.id }
        let tunnels = try await estate.allTunnels().sorted { $0.id < $1.id }
        let audit = try await base.auditLog.count()
        do {
            try await estate.consolidateTransactionally(vagueDrawer: vague, constituentIDs: constituentIDs,
                                                        addedBy: "fold-in-actor", now: now)
            Issue.record("\(label): consolidation into a living lineage must be refused")
        } catch {
            expectLivingLineageRefusal(error, label: label)
        }
        #expect(try await estate._peekDrawer(id: vague.id) == nil, "\(label): the vague drawer must be absent")
        #expect(try await estate._peekDrawer(id: living.id)?.state == .active,
                "\(label): the living drawer must keep its state; consolidation never supersedes")
        #expect(try await estate.allDrawers().sorted { $0.id < $1.id } == drawers,
                "\(label): drawer snapshot must not change")
        #expect(try await estate.allTunnels().sorted { $0.id < $1.id } == tunnels,
                "\(label): tunnel snapshot must not change")
        #expect(try await base.auditLog.count() == audit, "\(label): audit count must not change")
        for constituent in constituents {
            let stored = try await estate._peekDrawer(id: constituent.id)
            #expect(((stored?.operationalBitmap ?? 0) & DrawerFeatureFlags.representedByVague.rawValue) == 0,
                    "\(label): no constituent may carry bit 21")
        }
    }

    /// With no living drawer in the lineage, a missing constituent is refused as
    /// `drawerNotFound` naming that id, and nothing is written (LOCUSKIT_SPEC § 5,
    /// Consolidation).
    @Test("consolidation into a clean lineage with a missing constituent throws drawerNotFound for that id",
          arguments: ["InMemory", "SQLite"])
    func consolidationIntoCleanLineageWithMissingConstituentThrowsDrawerNotFound(_ backend: String) async throws {
        let base = storage(backend)
        let estate = try await Estate.create(storage: base, owner: owner, now: now)
        let constituents = try await captureConstituents(estate)
        let lineage = UUID()
        let vague = makeVague(parentNodeId: constituents[0].parentNodeId, lineageID: lineage)
        let missingID = UUID().uuidString
        let constituentIDs = constituents.map(\.id) + [missingID]
        let label = "\(backend) missing constituent, clean lineage"
        let drawers = try await estate.allDrawers().sorted { $0.id < $1.id }
        let tunnels = try await estate.allTunnels().sorted { $0.id < $1.id }
        let audit = try await base.auditLog.count()
        do {
            try await estate.consolidateTransactionally(vagueDrawer: vague, constituentIDs: constituentIDs,
                                                        addedBy: "fold-in-actor", now: now)
            Issue.record("\(label): consolidation with a missing constituent must be refused")
        } catch {
            if let locusError = error as? LocusKitError, case .drawerNotFound(let id) = locusError {
                #expect(id == missingID, "\(label): drawerNotFound must name the missing id; got \(id)")
            } else {
                Issue.record("\(label): expected drawerNotFound for the missing constituent, got \(error)")
            }
        }
        #expect(try await estate._peekDrawer(id: vague.id) == nil, "\(label): the vague drawer must be absent")
        #expect(try await estate.allDrawers().sorted { $0.id < $1.id } == drawers,
                "\(label): drawer snapshot must not change")
        #expect(try await estate.allTunnels().sorted { $0.id < $1.id } == tunnels,
                "\(label): tunnel snapshot must not change")
        #expect(try await base.auditLog.count() == audit, "\(label): audit count must not change")
        for constituent in constituents {
            let stored = try await estate._peekDrawer(id: constituent.id)
            #expect(((stored?.operationalBitmap ?? 0) & DrawerFeatureFlags.representedByVague.rawValue) == 0,
                    "\(label): no constituent may carry bit 21")
        }
    }

    @Test("a consolidation into a lineage that holds only historical rows captures, with no predecessor",
          arguments: ["InMemory", "SQLite"])
    func consolidationIntoHistoricalOnlyLineageCapturesWithNoPredecessor(_ backend: String) async throws {
        for historical in [State.superseded, .decayed, .withdrawn, .expired, .rejected] {
            let base = storage(backend)
            let estate = try await Estate.create(storage: base, owner: owner, now: now)
            let constituents = try await captureConstituents(estate)
            let lineage = UUID()
            let seeded = try await seedDrawer(in: lineage, state: historical, estate: estate, base: base)
            let vague = makeVague(parentNodeId: constituents[0].parentNodeId, lineageID: lineage)
            let label = "\(backend) \(historical)"
            try await estate.consolidateTransactionally(vagueDrawer: vague,
                                                        constituentIDs: constituents.map(\.id),
                                                        addedBy: "fold-in-actor", now: now)
            #expect(try await estate._peekDrawer(id: vague.id) != nil, "\(label): the vague drawer must be captured")
            #expect(try await estate._peekDrawer(id: seeded.id)?.state == historical,
                    "\(label): the historical drawer must keep its state")
            let supersedes = try await estate.allTunnels().filter { $0.kind == .supersedes }
            #expect(supersedes.isEmpty,
                    "\(label): a historical lineage has no predecessor to supersede; got \(supersedes.count)")
            let consolidated = try await estate.allTunnels().filter { $0.id.hasPrefix("_consolidated_from:\(vague.id):") }
            #expect(consolidated.count == 3,
                    "\(label): one consolidated-from tunnel per constituent; got \(consolidated.count)")
            for constituent in constituents {
                let stored = try await estate._peekDrawer(id: constituent.id)
                #expect(((stored?.operationalBitmap ?? 0) & DrawerFeatureFlags.representedByVague.rawValue) != 0,
                        "\(label): each constituent must carry bit 21")
            }
        }
    }
}
