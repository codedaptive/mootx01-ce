import CloudKit
import ConvergenceKit
import ConvergenceKitCloudKit
import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit

// P14DerivationSyncTests: the acceptance cursor's laps and rewind, a corrupt pointer, and fact results
// that cite a qualification receipt.

extension P14DerivationSyncTests {
    /// A corrupt acceptance pointer (its result digest does not match the
    /// result it names) makes that row invalid: the pass counts it and moves
    /// on, so the cursor passes the row.
    /// Rust twin: `a_corrupt_acceptance_pointer_is_counted_invalid_and_the_cursor_passes_it`.
    @Test("a corrupt acceptance pointer is counted invalid and the cursor passes the row")
    func aCorruptAcceptancePointerIsCountedInvalid() async throws {
        let p = try await pair(qualifiedNegative: true)
        for table in ["nodes", "drawers", "derivation_results"] { try await send(p, table: table) }
        #expect(try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now, policies: p.policies).accepted >= 1)
        let digest = try p.result.workKey.digest()
        #expect(try await p.sb.rowStore.update(table: "derivation_acceptance",
            values: ["result_digest": .text(String(repeating: "0", count: 64))],
            where: .eq(Column(table: "derivation_acceptance", name: "work_key_digest"), .text(digest))) == 1)
        await #expect(throws: DerivationStoreError.self, "the pointer is corrupt") {
            _ = try await DerivationStore(storage: p.sb).accepted(workKey: p.result.workKey)
        }
        #expect(try await p.b.rewindDerivationAcceptance(p.bh))
        let pass = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now, policies: p.policies)
        #expect(pass.invalid == 1 && pass.scanned >= 1)
        let next = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now, policies: p.policies)
        #expect(next.scanned == 0, "the cursor moved past the row")
    }

    /// The acceptance cursor laps: a pass that finds no row after it starts the
    /// next pass at the first row, so a refused row is checked again on the
    /// next lap without any rewind (the bound the 2S21k waiting rule reuses).
    @Test("the acceptance cursor laps, so a refused row is checked again on the next lap")
    func acceptanceCursorLaps() async throws {
        let p = try await pair(qualifiedNegative: true)
        for table in ["nodes", "drawers", "derivation_results"] { try await send(p, table: table) }
        let refusing = DerivationReceiverPolicies(accepted: [])
        let first = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now, policies: refusing)
        #expect(first.refused >= 1 && first.accepted == 0)
        let end = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now, policies: p.policies)
        #expect(end.scanned == 0, "the cursor sits after the last row")
        let lap = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now, policies: p.policies)
        #expect(lap.accepted >= 1)
        #expect(try await DerivationStore(storage: p.sb).accepted(workKey: p.result.workKey)?.resultID == p.result.resultID)
    }

    /// `mootx01 upgrade`'s rewind: a peer row refused under the old rules is
    /// checked again on the first pass after the step, without waiting for
    /// the lap, and accepted; a second step and pass change nothing.
    @Test("the upgrade rewind re-checks a refused row on the next pass; a second run changes nothing")
    func upgradeRewindRechecksRefusedRows() async throws {
        let p = try await pair(qualifiedNegative: true)
        for table in ["nodes", "drawers", "derivation_results"] { try await send(p, table: table) }
        let refused = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now,
                                                               policies: DerivationReceiverPolicies(accepted: []))
        #expect(refused.refused >= 1 && refused.accepted == 0)
        #expect(try await p.b.rewindDerivationAcceptance(p.bh), "a cursor was there to remove")
        let rechecked = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now, policies: p.policies)
        #expect(rechecked.accepted >= 1)
        let store = DerivationStore(storage: p.sb)
        #expect(try await store.accepted(workKey: p.result.workKey)?.resultID == p.result.resultID)
        let pointers = try await rows(p.sb, "derivation_acceptance")
        try await p.b.rewindDerivationAcceptance(p.bh)
        let again = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now, policies: p.policies)
        #expect(again.accepted == 0 && again.refused == 0 && again.retained == rechecked.accepted)
        #expect(try await rows(p.sb, "derivation_acceptance").count == pointers.count)
        #expect(try await store.accepted(workKey: p.result.workKey)?.resultID == p.result.resultID)
        let left = try await p.transport.outboxCountB()
        #expect(left == 0, "the rewind and the re-check write nothing that syncs; they left \(left) outbox entries")
    }

    /// A fact result whose ID sorts before the qualification receipt it cites:
    /// the first pass meets the result first and it waits (never refused);
    /// the same pass accepts the receipt, and the lap's re-check accepts the
    /// result.
    @Test("a fact result that sorts before its cited receipt waits, then is accepted on the next lap")
    func factResultSortingBeforeItsReceiptWaits() async throws {
        let p = try await pair(qualifiedNegative: true)
        let (fact, policies) = try await citingFactResult(p, before: true)
        for table in ["nodes", "drawers", "derivation_results"] { try await send(p, table: table) }
        let store = DerivationStore(storage: p.sb)
        let first = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now, policies: policies)
        #expect(first.waiting == 1 && first.refused == 0 && first.accepted >= 1)
        #expect(try await store.accepted(workKey: p.result.workKey)?.resultID == p.result.resultID)
        #expect(try await store.accepted(workKey: fact.workKey) == nil)
        let end = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now, policies: policies)
        #expect(end.scanned == 0)
        let lap = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now, policies: policies)
        #expect(lap.accepted == 1 && lap.waiting == 0)
        #expect(try await store.accepted(workKey: fact.workKey)?.resultID == fact.resultID)
    }

    /// A cited receipt that never arrives: the result waits on every lap, for
    /// as long as the receipt is missing (no expiry; one check per lap, at most
    /// `limit` rows per pass), and is never refused on that ground.
    @Test("a fact result whose cited receipt never arrives waits on every lap and is never refused")
    func factResultWithAMissingReceiptWaitsEveryLap() async throws {
        let p = try await pair(qualifiedNegative: true)
        let (fact, policies) = try await citingFactResult(p, before: false)
        for table in ["nodes", "drawers"] { try await send(p, table: table) }
        let day: TimeInterval = 86_400
        for lap in 0..<3 {
            let pass = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now.addingTimeInterval(Double(lap) * day),
                                                               policies: policies)
            #expect(pass.scanned == 1 && pass.waiting == 1 && pass.refused == 0, "lap \(lap)")
            let end = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now.addingTimeInterval(Double(lap) * day),
                                                              policies: policies)
            #expect(end.scanned == 0)
        }
        #expect(try await DerivationStore(storage: p.sb).accepted(workKey: fact.workKey) == nil)
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: fact.resultID, policies: policies, now: now) == .waiting)
    }
}
