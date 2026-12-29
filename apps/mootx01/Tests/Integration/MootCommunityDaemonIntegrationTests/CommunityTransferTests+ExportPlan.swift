// CommunityTransferTests+ExportPlan.swift
//
// exportScopes counts, refusal of unadvertised scopes, and read-only exportPlan (CORE-07 transfer).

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

    // MARK: - exportScopes returns candidate counts

    @Test("D1-T7: exportScopes returns non-empty scopes with real candidateCounts")
    func exportScopesReturnsRealCounts() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        _ = try await scratch.kit.capture(
            scratch.handle,
            CaptureFrame(
                content: "Exportable record for scope test",
                channel: .typed, room: "inbox",
                latticeAnchor: .udc("001"),
                addedBy: "test", embeddingModelID: "test",
                exportability: .public_
            ),
            now: transferDrawerCaptureInstant
        )

        let result = await coord.exportScopes(now: transferDrawerCaptureInstant)
        #expect(assertContentFrame(result))
        guard case .object(let obj) = result,
              case .object(let sc) = obj["structuredContent"],
              case .array(let scopes) = sc["scopes"] else {
            Issue.record("scopes field missing"); return
        }
        #expect(!scopes.isEmpty, "At least one scope expected")
        let hasPositiveCount = scopes.contains { scope in
            guard case .object(let s) = scope,
                  case .integer(let count) = s["candidateCount"] else { return false }
            return count >= 1
        }
        #expect(hasPositiveCount, "At least one scope should have candidateCount >= 1")

        let advertisedTokens = scopes.compactMap { scope -> String? in
            guard case .object(let fields) = scope,
                  case .string(let token) = fields["scopeToken"] else { return nil }
            return token
        }
        #expect(advertisedTokens == ["eligible-all"],
                "Community must advertise exactly its exportability-gated scope")
    }

    @Test("unadvertised export scopes are refused before a plan can become authority")
    func hiddenExportScopesAreRefused() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        _ = try await scratch.kit.capture(
            scratch.handle,
            CaptureFrame(
                content: "Private row must never be reachable through a hidden scope",
                channel: .typed, room: "inbox",
                latticeAnchor: .udc("001"),
                addedBy: "test", embeddingModelID: "test",
                exportability: .private_
            ),
            now: transferDrawerCaptureInstant
        )

        let bookmark = Data(scratch.destDirURL.absoluteString.utf8)
        for token in ["believed", "confirmed", "unconfirmed", "unknown"] {
            let fileName = "hidden-\(token).json"
            let result = await coord.exportPlan(
                bookmark: bookmark, fileName: fileName, scopeToken: token,
                now: transferDrawerCaptureInstant
            )
            #expect(structuredField(result, "outcome") == "failed")
            #expect(structuredField(result, "reason") == "policy-refused")
            #expect(!FileManager.default.fileExists(
                atPath: scratch.destDirURL.appendingPathComponent(fileName).path
            ))
        }
    }

    // MARK: - exportPlan is read-only, plan invariant holds

    @Test("D1-T8: exportPlan is read-only; plan invariant holds")
    func exportPlanIsReadOnly() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        _ = try await scratch.kit.capture(
            scratch.handle,
            CaptureFrame(
                content: "Exportable for plan test",
                channel: .typed, room: "inbox",
                latticeAnchor: .udc("001"),
                addedBy: "test", embeddingModelID: "test",
                exportability: .public_
            ),
            now: transferDrawerCaptureInstant
        )
        let countBefore = try await estateDrawerCount(scratch.kit, scratch.handle)
        let dirBookmark = Data(scratch.destDirURL.absoluteString.utf8)
        let result = await coord.exportPlan(
            bookmark: dirBookmark, fileName: "export-t8.json", scopeToken: "eligible-all",
            now: transferDrawerCaptureInstant
        )
        #expect(assertContentFrame(result))
        #expect(structuredField(result, "outcome") == "planned")

        if let plan = extractPlan(result), case .object(let p) = plan,
           case .integer(let est) = p["estimatedTransferCount"],
           case .integer(let excl) = p["policyExclusionCount"],
           case .integer(let cand) = p["candidateCount"] {
            #expect(est + excl <= cand)
        }

        let countAfter = try await estateDrawerCount(scratch.kit, scratch.handle)
        #expect(countAfter == countBefore,
                "Estate mutated during exportPlan: before=\(countBefore), after=\(countAfter)")
    }
}
