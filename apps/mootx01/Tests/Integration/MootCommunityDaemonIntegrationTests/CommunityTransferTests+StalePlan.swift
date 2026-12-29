// CommunityTransferTests+StalePlan.swift
//
// Stale and dead-coordinator plan tokens are denied{plan-stale} (CORE-07 transfer).

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP
import Mootx01TestSupport
import LocusKit
import GeniusLocusKit
import VaultKit
import PersistenceKit
import PersistenceKitInMemory

extension CommunityTransferTests {

    // MARK: - stale plan rejected

    @Test("D1-T10: stale plan (estate mutated after plan) → denied{plan-stale}")
    func stalePlanRejected() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        let seedURL = try scratch.writeSeedFile(recordCount: 2, prefix: "stale-t10")
        let planResult = await coord.importPlan(bookmark: Data(seedURL.absoluteString.utf8), now: transferDrawerCaptureInstant)
        #expect(structuredField(planResult, "outcome") == "planned")
        guard let planToken = extractPlanToken(planResult) else {
            Issue.record("planToken missing"); return
        }

        // Mutate the estate → fingerprint changes → plan becomes stale.
        _ = try await scratch.kit.capture(
            scratch.handle,
            CaptureFrame(
                content: "New record to invalidate plan fingerprint",
                channel: .typed, room: "inbox",
                latticeAnchor: .udc("001"),
                addedBy: "test", embeddingModelID: "test"
            ),
            now: transferDrawerCaptureInstant
        )

        let execResult = await coord.importExecute(planToken: planToken, now: transferDrawerCaptureInstant)
        #expect(structuredField(execResult, "outcome") == "denied",
                "Expected denied, got \(String(describing: structuredField(execResult, "outcome")))")
        #expect(structuredField(execResult, "reason") == "plan-stale",
                "Expected plan-stale, got \(String(describing: structuredField(execResult, "reason")))")
    }

    // MARK: - planToken from dead coordinator → denied{plan-stale}
    //
    // Plan tokens are held in memory only, so a restarted coordinator has an empty plan cache.
    // A structurally valid planToken whose plan is absent from the cache is denied{plan-stale};
    // a malformed token is failed{unexpected-failure}.
    //
    // This test covers the valid-but-unknown case: a planToken from a dead coordinator
    // instance returns denied{plan-stale} from a fresh instance.

    @Test("GAP-T1: planToken from dead coordinator returns denied{plan-stale} after restart")
    func planTokenFromDeadCoordinatorDenied() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }

        // Coordinator 1: create an import plan and capture its token.
        let coord1 = scratch.makeCoordinator()
        let seedURL = try scratch.writeSeedFile(recordCount: 2, prefix: "gap-t1")
        let planResult = await coord1.importPlan(bookmark: Data(seedURL.absoluteString.utf8), now: testNow)
        #expect(structuredField(planResult, "outcome") == "planned",
                "coord1 importPlan must succeed; got \(planResult)")
        guard let planToken = extractPlanToken(planResult) else {
            Issue.record("planToken missing from coord1 plan"); return
        }

        // coord1 goes out of scope — its in-memory plan cache is gone.
        // Coordinator 2: same layout directory, empty plan cache.
        let coord2 = scratch.makeCoordinator()

        // Execute with the planToken from coord1: plan UUID exists in the token
        // but NOT in coord2's plan cache → must return denied{plan-stale},
        // NOT failed{unexpected-failure}.
        let execResult = await coord2.importExecute(planToken: planToken, now: testNow)
        let outcome = structuredField(execResult, "outcome")
        let reason  = structuredField(execResult, "reason")

        #expect(outcome == "denied",
                "execute with dead coordinator's planToken must produce denied, got \(String(describing: outcome))")
        #expect(reason == "plan-stale",
                "reason must be plan-stale (not unexpected-failure), got \(String(describing: reason))")
    }

    // MARK: - Export planToken from dead coordinator → denied{plan-stale}

    @Test("GAP-T2: export planToken from dead coordinator returns denied{plan-stale}")
    func exportPlanTokenFromDeadCoordinatorDenied() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }

        // Capture an exportable record for coord1 to plan against.
        _ = try await scratch.kit.capture(
            scratch.handle,
            CaptureFrame(
                content: "Exportable for GAP-T2",
                channel: .typed, room: "inbox",
                latticeAnchor: .udc("001"),
                addedBy: "test", embeddingModelID: "test",
                exportability: .public_
            ),
            now: transferDrawerCaptureInstant
        )

        // Coordinator 1: create an export plan.
        let coord1 = scratch.makeCoordinator()
        let dirBookmark = Data(scratch.destDirURL.absoluteString.utf8)
        let planResult = await coord1.exportPlan(
            bookmark: dirBookmark,
            fileName: "gap-t2-export.json",
            scopeToken: "eligible-all",
            now: transferDrawerCaptureInstant
        )
        #expect(structuredField(planResult, "outcome") == "planned",
                "coord1 exportPlan must succeed; got \(planResult)")
        guard let planToken = extractPlanToken(planResult) else {
            Issue.record("planToken missing from coord1 export plan"); return
        }

        // Coordinator 2: same layout directory, fresh plan cache.
        let coord2 = scratch.makeCoordinator()

        // Execute export with the dead coordinator's planToken → denied{plan-stale}.
        let execResult = await coord2.exportExecute(planToken: planToken, now: transferDrawerCaptureInstant)
        let outcome = structuredField(execResult, "outcome")
        let reason  = structuredField(execResult, "reason")

        #expect(outcome == "denied",
                "export execute with dead planToken must produce denied, got \(String(describing: outcome))")
        #expect(reason == "plan-stale",
                "export reason must be plan-stale, got \(String(describing: reason))")
    }
}
