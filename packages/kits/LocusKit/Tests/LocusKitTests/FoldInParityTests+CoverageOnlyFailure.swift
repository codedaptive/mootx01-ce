// FoldInParityTests+CoverageOnlyFailure.swift
// FoldInParityTests: a coverage-only failure leaves the source committed and counts one capture telemetry event per call.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension FoldInParityTests {
    // MARK: A coverage-only failure leaves the source committed, and telemetry counts one event per call (LOCUSKIT_SPEC § 5 B-2)

    @Test("a coverage-only failure leaves the source committed and counts one capture telemetry event per call",
          arguments: ["InMemory", "SQLite"])
    func captureTelemetryReportsCommittedCaptureWhenCoverageFails(_ backend: String) async throws {
        try await plainCaptureCoverageFailure(backend)
        try await consolidationCoverageFailure(backend)
        try await foldInCoverageFailure(backend)
    }

    /// Plain capture: the drawer commits, the coverage update throws to the caller, and the one emission stands.
    private func plainCaptureCoverageFailure(_ backend: String) async throws {
        let base = storage(backend)
        let injecting = InjectingStorage(base: base)
        let estate = try await Estate.create(storage: injecting, owner: owner, now: now)
        let content = "coverage-fault capture"
        injecting.setCoverageFailure(true)
        var thrown: (any Error)?
        let emitted = try await countCaptureTelemetry(estate) {
            do {
                _ = try await estate.capture(captureFrame(content), now: now)
            } catch {
                thrown = error
            }
        }
        injecting.setCoverageFailure(false)
        let label = "\(backend) plain capture"
        #expect(thrown is InjectedCoverageFault,
                "\(label): the coverage failure must reach the caller; got \(String(describing: thrown))")
        let committed = try await estate.allDrawers().filter { $0.content == content }
        #expect(committed.count == 1, "\(label): the drawer must be committed once; got \(committed.count)")
        if let drawer = committed.first {
            let events = try await base.auditLog.eventsForRow(try #require(UUID(uuidString: drawer.id)))
            #expect(events.count == 1, "\(label): the committed drawer must carry its genesis audit row; got \(events.count)")
        }
        #expect(emitted == 1, "\(label): one capture telemetry event per call; got \(emitted)")
    }

    /// Consolidation: the vague drawer, its tunnels and the constituents' bit-21 marks commit, the
    /// coverage update throws to the caller, and the one emission stands.
    private func consolidationCoverageFailure(_ backend: String) async throws {
        let base = storage(backend)
        let injecting = InjectingStorage(base: base)
        let estate = try await Estate.create(storage: injecting, owner: owner, now: now)
        let constituents = try await captureConstituents(estate)
        let vague = makeVague(parentNodeId: constituents[0].parentNodeId)
        injecting.setCoverageFailure(true)
        var thrown: (any Error)?
        let emitted = try await countCaptureTelemetry(estate) {
            do {
                try await estate.consolidateTransactionally(vagueDrawer: vague,
                                                            constituentIDs: constituents.map(\.id),
                                                            addedBy: "fold-in-actor", now: now)
            } catch {
                thrown = error
            }
        }
        injecting.setCoverageFailure(false)
        let label = "\(backend) consolidation"
        #expect(thrown is InjectedCoverageFault,
                "\(label): the coverage failure must reach the caller; got \(String(describing: thrown))")
        #expect(try await estate._peekDrawer(id: vague.id) != nil, "\(label): the vague drawer must be committed")
        let consolidated = try await estate.allTunnels().filter { $0.id.hasPrefix("_consolidated_from:\(vague.id):") }
        #expect(consolidated.count == 3, "\(label): one consolidated-from tunnel per constituent; got \(consolidated.count)")
        for constituent in constituents {
            let stored = try await estate._peekDrawer(id: constituent.id)
            #expect(((stored?.operationalBitmap ?? 0) & DrawerFeatureFlags.representedByVague.rawValue) != 0,
                    "\(label): each constituent must carry bit 21")
        }
        #expect(emitted == 1, "\(label): one capture telemetry event per call; got \(emitted)")
    }

    /// Fold-in: v2, its supersedes and consolidated-from tunnels and the prior's flip commit, the
    /// coverage update throws to the caller, and the one emission stands.
    private func foldInCoverageFailure(_ backend: String) async throws {
        let base = storage(backend)
        let injecting = InjectingStorage(base: base)
        let (estate, prior, v2, constituents) = try await fixture(injecting, state: .active)
        injecting.setCoverageFailure(true)
        var thrown: (any Error)?
        let emitted = try await countCaptureTelemetry(estate) {
            do {
                try await fold(estate, prior: prior, v2: v2, constituents: constituents)
            } catch {
                thrown = error
            }
        }
        injecting.setCoverageFailure(false)
        let label = "\(backend) fold-in"
        #expect(thrown is InjectedCoverageFault,
                "\(label): the coverage failure must reach the caller; got \(String(describing: thrown))")
        #expect(try await estate._peekDrawer(id: v2.id) != nil, "\(label): v2 must be committed")
        #expect(try await estate._peekDrawer(id: prior.id)?.state == .superseded,
                "\(label): the prior's flip must be committed")
        let supersedes = try await estate.allTunnels().filter { $0.kind == .supersedes && $0.sourceDrawerId == v2.id }
        #expect(supersedes.count == 1, "\(label): v2 must carry one committed supersedes tunnel; got \(supersedes.count)")
        for constituent in constituents {
            let stored = try await estate._peekDrawer(id: constituent.id)
            #expect(((stored?.operationalBitmap ?? 0) & DrawerFeatureFlags.representedByVague.rawValue) != 0,
                    "\(label): each constituent must carry bit 21")
        }
        #expect(emitted == 1, "\(label): one capture telemetry event per call; got \(emitted)")
    }
}
