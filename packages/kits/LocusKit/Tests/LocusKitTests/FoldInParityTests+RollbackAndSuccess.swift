// FoldInParityTests+RollbackAndSuccess.swift
// FoldInParityTests: a fold-in's refused flip or failed write rolls everything back; a living prior is superseded atomically.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension FoldInParityTests {
    /// Runs a fold-in against a prior in `state` and checks the rollback. When `collide` is
    /// false, the prior's flip must be refused as a `disciplineViolation` from `state`'s raw
    /// value to superseded, and its reason must contain `refusalReason`.
    private func rollback(_ backend: String, state: State, collide: Bool,
                          refusalReason: String = "illegal state transition:") async throws {
        let base = storage(backend)
        let (estate, prior, v2, constituents) = try await fixture(base, state: state)
        if collide {
            let third = constituents[2]
            // Fail the final consolidated-from insert, after capture and earlier tunnel writes.
            try await estate.addTunnel(Tunnel(id: "_consolidated_from:\(v2.id):\(third.id)",
                sourceWing: "fold-in-wing", sourceRoom: "fold-in-room", sourceDrawerId: v2.id,
                targetWing: "fold-in-wing", targetRoom: "fold-in-room", targetDrawerId: third.id,
                label: "_consolidated_from", kind: .references, addedBy: "fold-in-actor", filedAt: now))
        }
        let drawers = try await estate.allDrawers().sorted { $0.id < $1.id }
        let tunnels = try await estate.allTunnels().sorted { $0.id < $1.id }
        let auditIDs = try await base.auditLog.iterate(after: nil, rowID: nil, limit: 10_000).map(\.eventID)
        let auditCount = try await base.auditLog.count()
        do {
            try await fold(estate, prior: prior, v2: v2, constituents: constituents)
            Issue.record("\(backend): fold-in must throw")
        } catch {
            if !collide {
                if let locusError = error as? LocusKitError,
                   case .disciplineViolation(let from, let to, let reason) = locusError {
                    #expect(from == state.rawValue,
                            "\(backend): the refused prior's raw state must be \(state.rawValue); got \(from)")
                    #expect(to == State.superseded.rawValue,
                            "\(backend): the flip target must be superseded (\(State.superseded.rawValue)); got \(to)")
                    #expect(reason.contains(refusalReason), "\(backend): preserve flip gate refusal, got \(reason)")
                } else {
                    Issue.record("\(backend): expected disciplineViolation gate refusal, got \(error)")
                }
            }
        }
        #expect(try await estate._peekDrawer(id: v2.id) == nil, "\(backend): v2 must roll back")
        #expect(try await estate._peekDrawer(id: prior.id)?.state == state, "\(backend): prior state must not change")
        for constituent in constituents {
            #expect(try await estate._peekDrawer(id: constituent.id)?.operationalBitmap == constituent.operationalBitmap,
                    "\(backend): constituent bitmap must not change")
        }
        #expect(try await estate.allDrawers().sorted { $0.id < $1.id } == drawers,
                "\(backend): drawer snapshot must not change")
        #expect(try await estate.allTunnels().sorted { $0.id < $1.id } == tunnels,
                "\(backend): tunnel snapshot must not change")
        #expect(try await base.auditLog.count() == auditCount, "\(backend): audit count must not change")
        #expect(try await base.auditLog.iterate(after: nil, rowID: nil, limit: 10_000).map(\.eventID) == auditIDs,
                "\(backend): sealed audit identities must not change")
    }

    private func success(_ backend: String, state: State) async throws {
        let base = storage(backend)
        let (estate, prior, v2, constituents) = try await fixture(base, state: state)
        try await fold(estate, prior: prior, v2: v2, constituents: constituents)
        #expect(try await estate._peekDrawer(id: v2.id) != nil)
        #expect(try await estate._peekDrawer(id: prior.id)?.state == .superseded)
        let tunnels = try await estate.allTunnels()
        let supersedes = tunnels.filter { $0.kind == .supersedes }
        #expect(supersedes.count == 1)
        #expect(supersedes.first?.sourceDrawerId == v2.id)
        #expect(supersedes.first?.targetDrawerId == prior.id)
        let consolidated = tunnels.filter { $0.label == "_consolidated_from" }
        #expect(consolidated.count == 3)
        for constituent in constituents {
            #expect(consolidated.filter { $0.sourceDrawerId == v2.id && $0.targetDrawerId == constituent.id }.count == 1)
            let loaded = try #require(try await estate._peekDrawer(id: constituent.id))
            #expect(loaded.operationalBitmap & DrawerFeatureFlags.representedByVague.rawValue != 0)
        }
    }

    @Test("fold_in_refused_flip_rolls_back", arguments: ["InMemory", "SQLite"])
    func fold_in_refused_flip_rolls_back(_ backend: String) async throws {
        try await rollback(backend, state: .pending, collide: false,
                           refusalReason: "illegal state transition: pending --supersede-->")
    }

    @Test("fold_in_failed_consolidated_from_write_rolls_back", arguments: ["InMemory", "SQLite"])
    func fold_in_failed_consolidated_from_write_rolls_back(_ backend: String) async throws {
        try await rollback(backend, state: .active, collide: true)
    }

    @Test("fold_in_active_prior_supersedes_atomically", arguments: ["InMemory", "SQLite"])
    func fold_in_active_prior_supersedes_atomically(_ backend: String) async throws {
        try await success(backend, state: .active)
    }

    @Test("fold_in_contested_prior_supersedes_atomically", arguments: ["InMemory", "SQLite"])
    func fold_in_contested_prior_supersedes_atomically(_ backend: String) async throws {
        try await success(backend, state: .contested)
    }

    @Test("fold_in_accepted_prior_supersedes_atomically", arguments: ["InMemory", "SQLite"])
    func fold_in_accepted_prior_supersedes_atomically(_ backend: String) async throws {
        try await success(backend, state: .accepted)
    }

    @Test("fold_in_superseded_prior_refused", arguments: ["InMemory", "SQLite"])
    func fold_in_superseded_prior_refused(_ backend: String) async throws {
        try await rollback(backend, state: .superseded, collide: false)
    }
}
