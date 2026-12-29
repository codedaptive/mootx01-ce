// FoldInParityTests+VaultFloor.swift
// FoldInParityTests: R-258 item 1, the vault floor judges the marks its own transaction reads.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension FoldInParityTests {
    // MARK: R-258 item 1: the vault floor judges the marks its own transaction reads

    /// Arms `injecting` to OR bit 30 into `drawer`'s stored bitmap before the next
    /// `.serializable` bracket opens. The raise goes through the base, outside any transaction.
    private func raiseVaultClassBeforeSourceTransaction(_ drawer: Drawer, on injecting: InjectingStorage) {
        let id = drawer.id
        let bitmap = drawer.operationalBitmap | DrawerFeatureFlags.isVaultClass.rawValue
        injecting.raiseBeforeSourceTransaction { rows in
            _ = try await rows.update(table: "drawers", values: ["operationalBitmap": .bitmap(bitmap)],
                                      where: .eq(Column(table: "drawers", name: "id"), .text(id)))
        }
    }

    /// A consolidation refused by the vault floor writes nothing: no vague drawer, no
    /// consolidated-from tunnel for it, no bit 21 on a constituent, no audit row.
    private func expectConsolidationNothingWritten(_ estate: Estate, base: any Storage, vague: Drawer,
                                                   constituents: [Drawer], audit: Int, label: String) async throws {
        #expect(try await estate._peekDrawer(id: vague.id) == nil, "\(label): the vague drawer must be absent")
        let vagueTunnels = try await estate.allTunnels().filter { $0.id.hasPrefix("_consolidated_from:\(vague.id):") }
        #expect(vagueTunnels.isEmpty, "\(label): no consolidated-from tunnel may exist for the vague drawer")
        for constituent in constituents {
            let stored = try await estate._peekDrawer(id: constituent.id)
            #expect(((stored?.operationalBitmap ?? 0) & DrawerFeatureFlags.representedByVague.rawValue) == 0,
                    "\(label): no constituent may carry bit 21")
        }
        #expect(try await base.auditLog.count() == audit, "\(label): no audit row may be appended")
    }

    /// A fold-in refused by the vault floor writes nothing: v2 absent, the prior still
    /// active, no supersedes or consolidated-from tunnel, no bit 21, no audit row.
    private func expectFoldInNothingWritten(_ estate: Estate, base: any Storage, prior: Drawer, v2: Drawer,
                                            constituents: [Drawer], audit: Int, label: String) async throws {
        #expect(try await estate._peekDrawer(id: v2.id) == nil, "\(label): v2 must be absent")
        #expect(try await estate._peekDrawer(id: prior.id)?.state == .active,
                "\(label): the prior must still be active, not superseded")
        let supersedes = try await estate.allTunnels().filter { $0.kind == .supersedes }
        #expect(supersedes.isEmpty, "\(label): no supersedes tunnel may be written")
        let consolidated = try await estate.allTunnels().filter { $0.id.hasPrefix("_consolidated_from:\(v2.id):") }
        #expect(consolidated.isEmpty, "\(label): no consolidated-from tunnel may be written")
        for constituent in constituents {
            let stored = try await estate._peekDrawer(id: constituent.id)
            #expect(((stored?.operationalBitmap ?? 0) & DrawerFeatureFlags.representedByVague.rawValue) == 0,
                    "\(label): no constituent may carry bit 21")
        }
        #expect(try await base.auditLog.count() == audit, "\(label): the audit count must not change")
    }

    @Test("consolidation's vault floor sees a constituent's bit 30 raised after the call starts",
          arguments: ["InMemory", "SQLite"])
    func consolidationVaultFloorSeesConstituentMarkRaisedInTransaction(_ backend: String) async throws {
        let base = storage(backend)
        let injecting = InjectingStorage(base: base)
        let estate = try await Estate.create(storage: injecting, owner: owner, now: now)
        let constituents = try await captureConstituents(estate)
        let vague = makeVague(parentNodeId: constituents[0].parentNodeId)
        raiseVaultClassBeforeSourceTransaction(constituents[0], on: injecting)
        let audit = try await base.auditLog.count()
        do {
            try await estate.consolidateTransactionally(vagueDrawer: vague,
                                                        constituentIDs: constituents.map(\.id),
                                                        addedBy: "fold-in-actor", now: now)
            Issue.record("\(backend) consolidation: a constituent whose bit 30 is raised after the call starts must be refused")
        } catch {
            expectVaultClassRefusal(error, label: "\(backend) consolidation")
        }
        try await expectConsolidationNothingWritten(estate, base: base, vague: vague,
                                                    constituents: constituents, audit: audit,
                                                    label: "\(backend) consolidation")
    }

    @Test("fold-in's vault floor sees a constituent's bit 30 raised after the call starts",
          arguments: ["InMemory", "SQLite"])
    func foldInVaultFloorSeesConstituentMarkRaisedInTransaction(_ backend: String) async throws {
        let base = storage(backend)
        let injecting = InjectingStorage(base: base)
        let (estate, prior, v2, constituents) = try await fixture(injecting, state: .active)
        raiseVaultClassBeforeSourceTransaction(constituents[0], on: injecting)
        let audit = try await base.auditLog.count()
        do {
            try await fold(estate, prior: prior, v2: v2, constituents: constituents)
            Issue.record("\(backend) fold-in: a constituent whose bit 30 is raised after the call starts must be refused")
        } catch {
            expectVaultClassRefusal(error, label: "\(backend) fold-in")
        }
        try await expectFoldInNothingWritten(estate, base: base, prior: prior, v2: v2,
                                             constituents: constituents, audit: audit,
                                             label: "\(backend) fold-in")
    }

    @Test("fold-in's vault floor sees the prior's bit 30 raised after the call starts",
          arguments: ["InMemory", "SQLite"])
    func foldInVaultFloorSeesPriorMarkRaisedInTransaction(_ backend: String) async throws {
        let base = storage(backend)
        let injecting = InjectingStorage(base: base)
        let (estate, prior, v2, constituents) = try await fixture(injecting, state: .active)
        raiseVaultClassBeforeSourceTransaction(prior, on: injecting)
        let audit = try await base.auditLog.count()
        do {
            try await fold(estate, prior: prior, v2: v2, constituents: constituents)
            Issue.record("\(backend) fold-in: a prior whose bit 30 is raised after the call starts must be refused")
        } catch {
            expectVaultClassRefusal(error, label: "\(backend) fold-in prior")
        }
        try await expectFoldInNothingWritten(estate, base: base, prior: prior, v2: v2,
                                             constituents: constituents, audit: audit,
                                             label: "\(backend) fold-in prior")
    }
}
