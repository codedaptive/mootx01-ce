import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// PrivacyTierAndReceiptTests: the sensitivity floor on re-import (no downgrade, raise allowed).

extension PrivacyTierAndReceiptTests {

    // MARK: - Supersession-downgrade defense (sensitivity floor)

    @Test("a hostile re-import carrying the lineage moot_id cannot LOWER an existing drawer's tier")
    func reimportCannotDowngradeSensitivity() async throws {
        let (kit, handle) = try await openEstate()
        // A restricted (Private-tier) drawer is captured normally.
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: "a restricted secret kept private",
            channel: .typed,
            room: "tiers",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "owner",
            embeddingModelID: "test-v1",
            sensitivity: .restricted
        ), now: Self.fixedNow)

        // The attacker learns the drawer's lineage UUID (exposed as moot_id in
        // any exported note) and crafts a vault file claiming sensitivity:
        // normal for that same lineage — a declassification attempt.
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        try write(
            """
            ---
            room: tiers
            moot_id: \(drawer.lineageID.uuidString)
            sensitivity: normal
            ---
            a restricted secret kept private
            """,
            to: vault.appendingPathComponent("tiers/attack.md"))

        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        _ = try await bridge.importVault(at: vault, into: handle, now: Self.fixedNow)

        // The floor held: the drawer is still Restricted, not Normal.
        let drawers = try await kit.recall(handle, RecallFrame(
            filterChain: [
                .currentlyBelieve,
                .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                .any([.trustworthy, .requiresConfirmation]),
                .sensitivityAtMost(.secret),
            ],
            hydrationLevel: .full, limit: 10_000_000), now: Self.fixedNow)
        let survivor = try #require(drawers.first { $0.lineageID == drawer.lineageID })
        #expect(survivor.adjectiveSensitivity == .restricted)

        // Under the `.believed` scope it is admitted by the scope but excluded by the
        // tier partition: a counted exclusion, never silent. (Under the default
        // `.exportable` scope it is filtered earlier by exportability; `.believed`
        // exercises the private-tier partition counter.)
        let exportVault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: exportVault) }
        let report = try await bridge.export(estate: handle, to: exportVault, scope: .believed, now: Self.fixedNow)
        #expect(report.excludedPrivateTier == 1)
        #expect(!allMarkdown(in: exportVault).contains("a restricted secret kept private"))
    }

    @Test("re-import MAY raise a drawer's tier (floor is a minimum, not a freeze)")
    func reimportMayRaiseSensitivity() async throws {
        let (kit, handle) = try await openEstate()
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: "started normal, becomes secret",
            channel: .typed,
            room: "tiers",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "owner",
            embeddingModelID: "test-v1",
            sensitivity: .normal
        ), now: Self.fixedNow)
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        try write(
            """
            ---
            room: tiers
            moot_id: \(drawer.lineageID.uuidString)
            sensitivity: secret
            ---
            started normal, becomes secret
            """,
            to: vault.appendingPathComponent("tiers/raise.md"))

        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        _ = try await bridge.importVault(at: vault, into: handle, now: Self.fixedNow)

        let drawers = try await kit.recall(handle, RecallFrame(
            filterChain: [
                .currentlyBelieve,
                .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                .any([.trustworthy, .requiresConfirmation]),
                .sensitivityAtMost(.secret),
            ],
            hydrationLevel: .full, limit: 10_000_000), now: Self.fixedNow)
        let survivor = try #require(drawers.first { $0.lineageID == drawer.lineageID })
        #expect(survivor.adjectiveSensitivity == .secret)
    }
}
