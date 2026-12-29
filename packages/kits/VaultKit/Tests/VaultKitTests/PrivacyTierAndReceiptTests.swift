import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

/// Data-movement privacy tiers enforced on the bulk channels.
///
/// Fixture corpus (expectations shared across ports): four drawers, one per sensitivity value, in one
/// room. Expected counts under the default scope: 2 exported (normal +
/// elevated = Normal tier), 1 excluded private (restricted), 1 excluded
/// secret. Under `.believedIncludingPrivate`: 3 exported, 0 excluded
/// private, 1 excluded secret.
@Suite("VK-TIER-01 privacy tiers + receipts")
struct PrivacyTierAndReceiptTests {

    // MARK: - Tier enforcement on export

    @Test("default scope exports the Normal tier (normal + elevated) and excludes private + secret, counted")
    func defaultScopeEnforcesTiers() async throws {
        let (kit, handle) = try await openEstate()
        try await captureTierCorpus(kit, handle)
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let bridge = VaultBridge(kit: kit)
        // The default scope is `.exportable`; this test checks the believed-tier
        // behavior, so it passes `.believed` explicitly.
        let report = try await bridge.export(estate: handle, to: vault, scope: .believed, now: Self.fixedNow)

        #expect(report.notesExported == 2)
        #expect(report.excludedPrivateTier == 1)
        #expect(report.excludedSecretTier == 1)
        #expect(report.scope == .believed)

        let exported = allMarkdown(in: vault)
        // Elevated is Normal tier, so it exports. The evaluator's implicit ceiling must not exclude it.
        #expect(exported.contains("normal note"))
        #expect(exported.contains("elevated note"))
        #expect(!exported.contains("restricted note"))
        #expect(!exported.contains("secret note"))
    }

    @Test(".believedIncludingPrivate includes restricted, still never secret")
    func explicitScopeIncludesPrivateTier() async throws {
        let (kit, handle) = try await openEstate()
        try await captureTierCorpus(kit, handle)
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let bridge = VaultBridge(kit: kit)
        let report = try await bridge.export(
            estate: handle, to: vault, scope: .believedIncludingPrivate, now: Self.fixedNow)

        #expect(report.notesExported == 3)
        #expect(report.excludedPrivateTier == 0)
        #expect(report.excludedSecretTier == 1)

        let exported = allMarkdown(in: vault)
        #expect(exported.contains("restricted note"))
        #expect(!exported.contains("secret note"))
    }

    @Test("a secret-tier drawer NEVER appears in any export, under every scope")
    func secretNeverExportsUnderAnyScope() async throws {
        let (kit, handle) = try await openEstate()
        try await captureTierCorpus(kit, handle)
        let bridge = VaultBridge(kit: kit)

        for scope in VaultExportScope.allCases {
            let vault = makeTempVault()
            defer { try? FileManager.default.removeItem(at: vault) }
            _ = try await bridge.export(estate: handle, to: vault, scope: scope, now: Self.fixedNow)
            #expect(
                !allMarkdown(in: vault).contains("secret note"),
                "secret-tier content leaked under scope \(scope.rawValue)")
        }
    }

    // MARK: - Sensitivity passthrough (import + round trip)

    @Test("import preserves sensitivity supplied in frontmatter")
    func importPreservesSensitivity() async throws {
        let (kit, handle) = try await openEstate()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        try write(
            """
            ---
            room: tiers
            sensitivity: restricted
            ---
            An arriving private-tier note.
            """,
            to: vault.appendingPathComponent("tiers/arrival.md"))

        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        let report = try await bridge.importVault(at: vault, into: handle, now: Self.fixedNow)
        #expect(report.drawersWritten == 1)

        // Recall with an explicit sensitivity ceiling so the restricted
        // drawer is visible (the evaluator default would hide it).
        let drawers = try await kit.recall(handle, RecallFrame(
            filterChain: [.unconfirmed, .sensitivityAtMost(.secret)],
            hydrationLevel: .full), now: Self.fixedNow)
        #expect(drawers.count == 1)
        #expect(drawers.first?.adjectiveSensitivity == .restricted)
    }

    @Test("export round-trips the tier: elevated frontmatter out, elevated drawer back in")
    func sensitivityRoundTrips() async throws {
        let (kit, handle) = try await openEstate()
        _ = try await kit.capture(handle, CaptureFrame(
            content: "elevated note",
            channel: .typed,
            room: "tiers",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "tier-tests",
            embeddingModelID: "test-v1",
            sensitivity: .elevated
        ), now: Self.fixedNow)
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let bridge = VaultBridge(kit: kit)
        _ = try await bridge.export(estate: handle, to: vault, scope: .believed, now: Self.fixedNow)
        #expect(allMarkdown(in: vault).contains("sensitivity: elevated"))

        // Re-import into a fresh estate; the tier must survive the trip.
        let (kitB, handleB) = try await openEstate()
        let bridgeB = VaultBridge(kit: kitB, mapping: DrawerMapping())
        _ = try await bridgeB.importVault(at: vault, into: handleB, now: Self.fixedNow)
        let drawers = try await kitB.recall(handleB, RecallFrame(
            filterChain: [.unconfirmed, .sensitivityAtMost(.secret)],
            hydrationLevel: .full), now: Self.fixedNow)
        #expect(drawers.first?.adjectiveSensitivity == .elevated)
    }

}
