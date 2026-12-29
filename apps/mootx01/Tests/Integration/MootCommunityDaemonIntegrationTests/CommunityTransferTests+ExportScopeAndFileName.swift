// CommunityTransferTests+ExportScopeAndFileName.swift
//
// exportPlan accepts safe file names; eligible-all excludes private drawers (CORE-07 transfer).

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

    // MARK: - exportPlan accepts a valid file name

    @Test("F13-T2: exportPlan accepts a safe file name and returns planned (regression guard)")
    func exportPlanAcceptsValidFileName() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        _ = try await scratch.kit.capture(
            scratch.handle,
            CaptureFrame(
                content: "Record for F13 valid-name regression check",
                channel: .typed, room: "inbox",
                latticeAnchor: .udc("001"),
                addedBy: "test", embeddingModelID: "test",
                exportability: .public_
            ),
            now: transferDrawerCaptureInstant
        )

        let dirBookmark = Data(scratch.destDirURL.absoluteString.utf8)

        // Safe names: flat file name, no traversal, no slashes.
        let safeNames = ["export.json", "my-export-2026.json", "abc_def.json"]
        for safeName in safeNames {
            let result = await coord.exportPlan(
                bookmark: dirBookmark,
                fileName: safeName,
                scopeToken: "eligible-all",
                now: transferDrawerCaptureInstant
            )
            let outcome = structuredField(result, "outcome")
            #expect(
                outcome == "planned",
                "safe fileName '\(safeName)' must produce planned, got \(String(describing: outcome))"
            )
        }
    }

    // MARK: - export excludes private drawers from eligible-all scope

    @Test("D1-T16: .private_ drawers excluded from eligible-all scope; only .public_ transfers")
    func exportExcludesPrivateDrawers() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        // Capture one exportable (.public_) and one non-exportable (.private_) drawer.
        // The eligible-all scope is backed by VaultExportScope.exportable, which filters
        // for exportability == .public_ at the estate level. The .private_ drawer is outside
        // the scope entirely — it does not appear in candidateCount or estimatedTransferCount.
        _ = try await scratch.kit.capture(
            scratch.handle,
            CaptureFrame(
                content: "Public exportable record",
                channel: .typed, room: "inbox",
                latticeAnchor: .udc("001"),
                addedBy: "test", embeddingModelID: "test",
                exportability: .public_
            ),
            now: transferDrawerCaptureInstant
        )
        _ = try await scratch.kit.capture(
            scratch.handle,
            CaptureFrame(
                content: "Private non-exportable record",
                channel: .typed, room: "inbox",
                latticeAnchor: .udc("001"),
                addedBy: "test", embeddingModelID: "test",
                exportability: .private_   // outside eligible-all scope: not counted at all
            ),
            now: transferDrawerCaptureInstant
        )

        let dirBookmark = Data(scratch.destDirURL.absoluteString.utf8)
        let result = await coord.exportPlan(
            bookmark: dirBookmark, fileName: "t16-export.json", scopeToken: "eligible-all",
            now: transferDrawerCaptureInstant
        )
        #expect(structuredField(result, "outcome") == "planned")
        if let plan = extractPlan(result), case .object(let p) = plan {
            // Only the .public_ drawer is in scope — estimatedTransferCount must be exactly 1.
            if case .integer(let est) = p["estimatedTransferCount"] {
                // Only the .public_ drawer transfers; private drawer is outside scope.
                #expect(Int(est) == 1, "Expected exactly 1 exportable drawer, got \(est)")
            }
            // candidateCount should also be 1 — private drawer is outside eligible-all scope.
            if case .integer(let cand) = p["candidateCount"] {
                #expect(Int(cand) == 1, "Expected candidateCount=1, got \(cand)")
            }
        }
    }
}
