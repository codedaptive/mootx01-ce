// TwoEstateFixture+Convergence.swift
//
// Convergence rounds, engine restart and the converged-state assertion for a fixture.
//
// Converged state assertion:
//   assertSyncMetaMatch(table:) reads _ck_sync_meta on both estates and
//   verifies both have the same set of (primary_key, sync_hlc, is_deleted)
//   tuples. Full-width wire HLCs and user-row values need separate assertions.

import Foundation
import Testing
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
@testable import ConvergenceKitCloudKit

extension TwoEstateFixture {

    // MARK: - runConvergence

    /// Run `rounds` push-push-pull-pull cycles (A pushes, B pushes, A pulls, B pulls).
    /// Yields briefly before each push to let observer tasks process pending writes.
    /// Returns a ConvergenceReport with per-estate push/pull counts.
    @discardableResult
    public func runConvergence(rounds: Int = 2) async throws -> ConvergenceReport {
        var pushedA = 0, pushedB = 0, pulledA = 0, pulledB = 0

        for _ in 0..<rounds {
            // Give asynchronously scheduled observers opportunities to append before
            // pushing. A fixed number of yields does not guarantee their completion;
            // use the write helpers when a matching outbox entry must be awaited.
            for _ in 0..<20 { await Task.yield() }

            let rA = try await engineA.push()
            let rB = try await engineB.push()
            let pA = try await engineA.pull()
            let pB = try await engineB.pull()

            pushedA += rA.pushed
            pushedB += rB.pushed
            pulledA += pA.pulled
            pulledB += pB.pulled
        }

        return ConvergenceReport(pushedA: pushedA, pushedB: pushedB,
                                 pulledA: pulledA, pulledB: pulledB)
    }

    // MARK: - Crash / restart simulation

    /// Disable an engine and enable a fresh one over the same storage and fake.
    ///
    /// Reloads durable outbox leftovers and the server token, and claims a slot.
    /// Uses `manifestA` when `engine` is `engineA`, otherwise `manifestB`.
    /// The returned engine has its automatic drain detached for explicit transport.
    /// It does not replace `engineA` or `engineB`: the caller retains, drives and
    /// disables it directly rather than using the fixture's estate conveniences.
    public func restartEngine(_ engine: CloudKitSyncEngine, storage: any Storage) async throws -> CloudKitSyncEngine {
        try await engine.disable()
        let fresh = CloudKitSyncEngine(containerIdentifier: nil)
        await fresh.stateActor.setTestDatabase(cloud)
        try await fresh.enable(manifest: engine === engineA ? manifestA : manifestB, storage: storage)
        // enable() armed a drain when the restart found outbox leftovers. The
        // scenarios push and pull explicitly, so the restarted engine carries no
        // background drain, as the explicit-transport suites expect.
        await fresh.stateActor.detachDrainDebouncer()
        return fresh
    }

    // MARK: - assertSyncMetaMatch

    /// Compare both estates' `_ck_sync_meta` primary keys, packed HLCs and deletion flags.
    ///
    /// Records mismatches as Swift Testing issues, rather than throwing
    /// `FixtureError.convergenceMismatch`; storage read errors still propagate.
    /// Sorts by primary key so insertion order does not affect the comparison.
    /// This helper does not compare user-row values or full-width HLC wire bytes.
    public func assertSyncMetaMatch(table: String) async throws {
        let metaA = try await syncMetaA(table: table)
        let metaB = try await syncMetaB(table: table)

        func primaryKey(of row: StorageRow) -> String {
            if case .text(let s) = row["primary_key"] { return s }
            return ""
        }
        let sortedA = metaA.sorted { primaryKey(of: $0) < primaryKey(of: $1) }
        let sortedB = metaB.sorted { primaryKey(of: $0) < primaryKey(of: $1) }

        #expect(sortedA.count == sortedB.count,
                "sync-meta row counts differ: A=\(sortedA.count) B=\(sortedB.count)")

        for (a, b) in zip(sortedA, sortedB) {
            #expect(a["primary_key"] == b["primary_key"],
                    "sync-meta primary_key mismatch: \(String(describing: a["primary_key"])) vs \(String(describing: b["primary_key"]))")
            #expect(a["sync_hlc"] == b["sync_hlc"],
                    "sync-meta HLC mismatch for key \(primaryKey(of: a)): A=\(String(describing: a["sync_hlc"])) B=\(String(describing: b["sync_hlc"]))")
            #expect(a["is_deleted"] == b["is_deleted"],
                    "sync-meta is_deleted mismatch for key \(primaryKey(of: a))")
        }
    }
}
