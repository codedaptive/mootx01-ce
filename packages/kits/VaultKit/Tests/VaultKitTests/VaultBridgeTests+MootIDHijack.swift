import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// VaultBridgeTests: the moot_id hijack guard for notes at a foreign path.
// Over 150 lines: one suite extension keeping the hijack-guard tests together; each builds its own victim drawer and hostile note.

extension VaultBridgeTests {

    // MARK: - moot_id hijack guard

    /// Security regression: a vault file that claims an existing
    /// drawer's moot_id but carries DIFFERENT body content must NOT replace that
    /// drawer's body. The path-identity discriminator fires when the hostile note
    /// comes from a DIFFERENT vault path than the one the export would have assigned
    /// to the victim drawer. The guard rejects the moot_id claim and files the import
    /// under the file's own FNV-derived lineage instead, leaving the victim's
    /// drawer untouched and the attacker's content isolated in a new drawer.
    ///
    /// The hostile file lives at "attack/hostile.md" — a path that does not match
    /// the victim drawer's computed export path ("Agentic Memory/target/<victim-slug>"),
    /// so the path-identity check correctly identifies it as foreign.
    @Test("hostile moot_id claiming an existing lineage with different content does not replace the original")
    func mootIDHijackGuardBlocksBodyReplacement() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date(timeIntervalSince1970: 1_750_000_000)

        // 1. Capture the victim drawer through the normal path.
        let victimContent = "original content that must not be replaced"
        let victim = try await kit.capture(handle, CaptureFrame(
            content: victimContent,
            channel: .typed,
            room: "target",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "owner",
            embeddingModelID: "test-v1"), now: now)

        // 2. Craft a hostile vault file: same moot_id (victim's lineage UUID) but
        //    attacker-supplied body. This simulates an attacker learning the UUID
        //    from a prior export and building a file to overwrite the victim's body.
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let hostileFile = vault.appendingPathComponent("attack/hostile.md")
        try FileManager.default.createDirectory(
            at: hostileFile.deletingLastPathComponent(), withIntermediateDirectories: true)
        try """
            ---
            room: target
            moot_id: \(victim.lineageID.uuidString)
            ---
            attacker-controlled replacement content
            """.write(to: hostileFile, atomically: true, encoding: .utf8)

        // 3. Import the hostile vault file.
        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        let report = try await bridge.importVault(at: vault, into: handle, now: now)

        // 4. The hostile file carries a different body, so the guard fires:
        //    the moot_id claim is rejected and the file lands under its own
        //    FNV lineage. One new drawer is written (the hostile file itself).
        #expect(report.drawersWritten == 1,
                "hostile file with different body must land as a new drawer, not an update")

        // 5. The victim's content is completely unchanged.
        let allDrawers = try await kit.recall(handle, RecallFrame(
            filterChain: [
                .currentlyBelieve,
                .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                .any([.trustworthy, .requiresConfirmation]),
            ],
            hydrationLevel: .full, limit: 10_000_000), now: now)
        let victimAfter = try #require(
            allDrawers.first { $0.lineageID == victim.lineageID },
            "victim lineage must still exist in the estate")
        #expect(victimAfter.content == victimContent,
                "victim drawer content must be unchanged after hostile import")
        #expect(allDrawers.count == 2,
                "estate must have exactly the victim drawer + the isolated hostile drawer")
    }

    /// Security regression (all-tier gap): the lineage-hijack guard must fire even
    /// when the victim drawer is CONFIRMED (userConfirmed), not just when it is
    /// unconfirmed. The collision scan must cover confirmed lineages, or a hostile
    /// note claiming one would bypass the guard.
    ///
    /// Sequence:
    ///   1. Capture a victim drawer and confirm it (moves from unconfirmed → userConfirmed).
    ///   2. Craft a hostile vault file: same moot_id, different body, different path.
    ///   3. Import the hostile file.
    ///   4. Guard must fire: the moot_id claim is rejected, hostile lands under its
    ///      own FNV lineage, victim's content is unchanged.
    @Test("Finding 6: hostile moot_id claiming a CONFIRMED lineage with different content is rejected")
    func mootIDHijackGuardBlocksBodyReplacementOnConfirmedLineage() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date(timeIntervalSince1970: 1_750_000_000)

        // 1. Capture the victim drawer and confirm it.
        let victimContent = "confirmed content that a hostile note must not replace"
        let victim = try await kit.capture(handle, CaptureFrame(
            content: victimContent,
            channel: .typed,
            room: "secure",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "owner",
            embeddingModelID: "test-v1"), now: now)
        // Confirm the drawer, moving it out of the unconfirmed pool. The collision
        // scan must still see it.
        try await kit.mutate(
            handle, MutateFrame(rowID: victim.id, kind: .confirm), now: now)

        // 2. Craft a hostile vault file: claims victim's moot_id, different body, foreign path.
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let hostileFile = vault.appendingPathComponent("attack/confirmed-hijack.md")
        try FileManager.default.createDirectory(
            at: hostileFile.deletingLastPathComponent(), withIntermediateDirectories: true)
        try """
            ---
            room: secure
            moot_id: \(victim.lineageID.uuidString)
            ---
            attacker-controlled replacement content targeting a confirmed drawer
            """.write(to: hostileFile, atomically: true, encoding: .utf8)

        // 3. Import the hostile vault file.
        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        let report = try await bridge.importVault(at: vault, into: handle, now: now)

        // 4. Guard must have fired: hostile lands as a NEW drawer (moot_id claim rejected),
        //    not as an update to the victim.
        #expect(report.drawersWritten == 1,
                "hostile file must land as a new drawer, not an update to the confirmed victim")

        // 5. Victim's content must be completely unchanged.
        let allDrawers = try await kit.recall(handle, RecallFrame(
            filterChain: [
                .currentlyBelieve,
                .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                .any([.trustworthy, .requiresConfirmation]),
                .sensitivityAtMost(.secret),
            ],
            hydrationLevel: .full, limit: 10_000_000), now: now)
        let victimAfter = try #require(
            allDrawers.first { $0.lineageID == victim.lineageID },
            "confirmed victim lineage must still exist in the estate")
        #expect(victimAfter.content == victimContent,
                "confirmed victim drawer content must be unchanged after hostile import")
        // Estate has the confirmed victim + the isolated hostile drawer.
        #expect(allDrawers.count == 2,
                "estate must have exactly the confirmed victim + the isolated hostile drawer")
    }

    /// Security regression (all-tier gap): the lineage-hijack guard must fire even
    /// when the victim drawer has elevated sensitivity (.restricted). The collision
    /// scan must not exclude restricted or secret drawers, or a hostile note could
    /// claim those lineage UUIDs.
    @Test("Finding 6: hostile moot_id claiming a RESTRICTED lineage with different content is rejected")
    func mootIDHijackGuardBlocksBodyReplacementOnRestrictedLineage() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date(timeIntervalSince1970: 1_750_000_000)

        // 1. Capture the victim drawer at restricted sensitivity tier.
        let victimContent = "restricted content that must never be overwritten by a hostile import"
        let victim = try await kit.capture(handle, CaptureFrame(
            content: victimContent,
            channel: .typed,
            room: "classified",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "owner",
            embeddingModelID: "test-v1",
            sensitivity: .restricted), now: now)

        // 2. Craft a hostile vault file: claims victim's moot_id, different body, foreign path.
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let hostileFile = vault.appendingPathComponent("attack/restricted-hijack.md")
        try FileManager.default.createDirectory(
            at: hostileFile.deletingLastPathComponent(), withIntermediateDirectories: true)
        try """
            ---
            room: classified
            moot_id: \(victim.lineageID.uuidString)
            sensitivity: restricted
            ---
            attacker-controlled replacement content targeting a restricted drawer
            """.write(to: hostileFile, atomically: true, encoding: .utf8)

        // 3. Import the hostile vault file.
        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        let report = try await bridge.importVault(at: vault, into: handle, now: now)

        // 4. Guard must have fired: hostile lands as a NEW drawer (moot_id claim rejected).
        #expect(report.drawersWritten == 1,
                "hostile file must land as a new drawer, not an update to the restricted victim")

        // 5. Verify victim's content is unchanged. sensitivityAtMost(.secret) includes
        //    restricted drawers, as the collision scan does.
        let allDrawers = try await kit.recall(handle, RecallFrame(
            filterChain: [
                .currentlyBelieve,
                .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                .any([.trustworthy, .requiresConfirmation]),
                .sensitivityAtMost(.secret),
            ],
            hydrationLevel: .full, limit: 10_000_000), now: now)
        let victimAfter = try #require(
            allDrawers.first { $0.lineageID == victim.lineageID },
            "restricted victim lineage must still exist in the estate")
        #expect(victimAfter.content == victimContent,
                "restricted victim drawer content must be unchanged after hostile import")
        #expect(allDrawers.count == 2,
                "estate must have the restricted victim + the isolated hostile drawer")
    }
}
