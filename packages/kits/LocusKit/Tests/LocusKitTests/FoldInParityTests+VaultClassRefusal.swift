// FoldInParityTests+VaultClassRefusal.swift
// FoldInParityTests: a vault-class refusal leaves nothing written, for consolidation and fold-in.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension FoldInParityTests {
    // MARK: A vault-class refusal leaves nothing written

    /// OR `bits` into a stored drawer's operational bitmap, written directly to storage.
    private func addOperationalBits(_ bits: Int64, to drawer: Drawer, storage: any Storage) async throws {
        _ = try await storage.rowStore.update(table: "drawers",
            values: ["operationalBitmap": .bitmap(drawer.operationalBitmap | bits)],
            where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
    }

    @Test("a vault-class refusal leaves nothing written, for consolidation and fold-in", arguments: ["InMemory", "SQLite"])
    func vaultClassRefusalLeavesNothingWritten(_ backend: String) async throws {
        try await consolidationVaultRefusal(backend)
        try await foldInVaultRefusal(backend)
    }

    /// A vague drawer built from a vault-class constituent must carry bit 30. The
    /// refusal must leave the vague drawer, its tunnels, the constituents' bit 21
    /// and the audit log exactly as they were.
    private func consolidationVaultRefusal(_ backend: String) async throws {
        let base = storage(backend)
        let estate = try await Estate.create(storage: base, owner: owner, now: now)
        let constituents = try await captureConstituents(estate)
        try await addOperationalBits(DrawerFeatureFlags.isVaultClass.rawValue, to: constituents[0], storage: base)
        let vague = makeVague(parentNodeId: constituents[0].parentNodeId)
        let audit = try await base.auditLog.count()
        do {
            try await estate.consolidateTransactionally(vagueDrawer: vague,
                                                        constituentIDs: constituents.map(\.id),
                                                        addedBy: "fold-in-actor", now: now)
            Issue.record("\(backend) consolidation: a vague drawer without bit 30 must be refused")
        } catch {
            expectVaultClassRefusal(error, label: "\(backend) consolidation")
        }
        #expect(try await estate._peekDrawer(id: vague.id) == nil,
                "\(backend) consolidation: the vague drawer must be absent")
        let vagueTunnels = try await estate.allTunnels().filter { $0.id.hasPrefix("_consolidated_from:\(vague.id):") }
        #expect(vagueTunnels.isEmpty,
                "\(backend) consolidation: no consolidated-from tunnel may exist for the vague drawer")
        for constituent in constituents {
            let stored = try await estate._peekDrawer(id: constituent.id)
            #expect(((stored?.operationalBitmap ?? 0) & DrawerFeatureFlags.representedByVague.rawValue) == 0,
                    "\(backend) consolidation: no constituent may carry bit 21")
        }
        #expect(try await base.auditLog.count() == audit,
                "\(backend) consolidation: no audit row may be appended")
    }

    /// A fold-in v2 must carry bit 30 when the prior vague item does. The refusal
    /// must leave v2 absent, the prior active, no supersedes or consolidated-from
    /// tunnel, no bit 21 and no audit row for v2.
    private func foldInVaultRefusal(_ backend: String) async throws {
        let base = storage(backend)
        let (estate, prior, v2, constituents) = try await fixture(base, state: .active)
        try await addOperationalBits(DrawerFeatureFlags.isVaultClass.rawValue, to: prior, storage: base)
        let v2Row = try #require(UUID(uuidString: v2.id))
        let audit = try await base.auditLog.count()
        do {
            try await fold(estate, prior: prior, v2: v2, constituents: constituents)
            Issue.record("\(backend) fold-in: a v2 without the prior's bit 30 must be refused")
        } catch {
            expectVaultClassRefusal(error, label: "\(backend) fold-in")
        }
        #expect(try await estate._peekDrawer(id: v2.id) == nil, "\(backend) fold-in: v2 must be absent")
        #expect(try await estate._peekDrawer(id: prior.id)?.state == .active,
                "\(backend) fold-in: the prior must still be active, not superseded")
        let supersedes = try await estate.allTunnels().filter { $0.kind == .supersedes }
        #expect(supersedes.isEmpty, "\(backend) fold-in: no supersedes tunnel may be written")
        let consolidated = try await estate.allTunnels().filter { $0.id.hasPrefix("_consolidated_from:\(v2.id):") }
        #expect(consolidated.isEmpty, "\(backend) fold-in: no consolidated-from tunnel may be written")
        for constituent in constituents {
            let stored = try await estate._peekDrawer(id: constituent.id)
            #expect(((stored?.operationalBitmap ?? 0) & DrawerFeatureFlags.representedByVague.rawValue) == 0,
                    "\(backend) fold-in: no constituent may carry bit 21")
        }
        #expect(try await base.auditLog.eventsForRow(v2Row).isEmpty,
                "\(backend) fold-in: no audit row may be appended for v2")
        #expect(try await base.auditLog.count() == audit, "\(backend) fold-in: the audit count must not change")
    }
}
