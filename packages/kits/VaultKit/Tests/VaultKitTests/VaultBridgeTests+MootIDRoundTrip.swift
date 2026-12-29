import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// VaultBridgeTests: moot_id lineage across export and re-import, renamed and same-path edits.
// Over 150 lines: one suite extension keeping the moot_id lineage tests together; they share the export-then-re-import flow.

extension VaultBridgeTests {

    // MARK: - moot_id round-trip identity tests

    @Test("export→re-import preserves lineage via moot_id (no duplicate drawers)")
    func mootIDPreservesLineageOnRoundTrip() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let sourceVault = try seedVault()
        let exportVault = makeTempVault()
        defer {
            try? FileManager.default.removeItem(at: sourceVault)
            try? FileManager.default.removeItem(at: exportVault)
        }

        let mapping = DrawerMapping()
        let bridge = VaultBridge(kit: kit, mapping: mapping)
        let first = try await bridge.importVault(at: sourceVault, into: handle, now: now)
        #expect(first.drawersWritten == 1)

        // Export — moot_id is written into frontmatter.
        try await bridge.export(estate: handle, to: exportVault, scope: .believed, now: now)

        // Re-import the exported vault. The moot_id must map back to the
        // SAME lineage, so it must not create a new drawer. The body content
        // (flattenedBody) is the same in the exported vault — the only
        // difference is the moot_id frontmatter key, which is NOT part of the
        // body — so the idempotent guard fires: skippedUnchanged, not updated.
        let second = try await bridge.importVault(at: exportVault, into: handle, now: now)
        #expect(second.drawersWritten == 0, "moot_id re-import must not create a duplicate drawer")
        // Content is identical (moot_id in frontmatter, not in body), so
        // the idempotent guard fires.
        #expect(second.drawersSkippedUnchanged == 1, "re-import via moot_id with unchanged body must be skipped-unchanged")

        // Drawer count stable at 1.
        let drawers = try await currentDrawers(kit, handle, now: now)
        #expect(drawers.count == 1)
    }

    @Test("renaming exported file but keeping moot_id preserves lineage on re-import")
    func renamedFileWithMootIDPreservesLineage() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let sourceVault = try seedVault()
        let exportVault = makeTempVault()
        defer {
            try? FileManager.default.removeItem(at: sourceVault)
            try? FileManager.default.removeItem(at: exportVault)
        }

        let mapping = DrawerMapping()
        let bridge = VaultBridge(kit: kit, mapping: mapping)
        _ = try await bridge.importVault(at: sourceVault, into: handle, now: now)
        try await bridge.export(estate: handle, to: exportVault, scope: .believed, now: now)

        // Find the exported .md file, rename it.
        let original = try #require(firstMDFile(in: exportVault))
        let renamed = original.deletingLastPathComponent()
            .appendingPathComponent("completely-different-name.md")
        try FileManager.default.moveItem(at: original, to: renamed)

        // Re-import the vault with the renamed file. moot_id in frontmatter
        // must win over the new filename's FNV-derived key.
        let report = try await bridge.importVault(at: exportVault, into: handle, now: now)
        // Must not write a new drawer even though the file was renamed.
        // Body content is unchanged (moot_id is frontmatter, not body), so
        // the idempotent guard fires: skippedUnchanged.
        #expect(report.drawersWritten == 0, "moot_id must win over filename after rename — no new drawer")
        #expect(report.drawersSkippedUnchanged == 1, "renamed file with unchanged body must be skipped-unchanged")
        let drawers = try await currentDrawers(kit, handle, now: now)
        #expect(drawers.count == 1, "rename must not create a duplicate drawer")
    }

    /// Regression guard: a legitimate round-trip edit (same path, changed body) must
    /// supersede the existing drawer, NOT create a duplicate. A check that compared
    /// the path against the FNV hash of the lineage would always fire for normally
    /// captured drawers (their lineage IDs are random), so every edited exported note
    /// would land as a new drawer.
    ///
    /// Sequence:
    ///   1. Capture a drawer normally (random lineageID).
    ///   2. Export — the drawer is written to vault at a deterministic path with
    ///      moot_id = drawer.lineageID in the frontmatter.
    ///   3. Edit the exported file IN PLACE (same path, body appended).
    ///   4. Re-import — must supersede: drawersUpdated=1, drawersWritten=0,
    ///      estate count still 1.
    @Test("same-path round-trip edit supersedes the existing drawer (path-identity discriminator regression)")
    func samepathRoundTripEditSupersedes() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        // 1. Capture one drawer normally.
        let originalContent = "Round-trip regression: original body."
        _ = try await kit.capture(handle, CaptureFrame(
            content: originalContent,
            channel: .typed,
            room: "roundtrip",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "test",
            embeddingModelID: "test-v1"), now: Date(timeIntervalSince1970: 1_750_000_000))
        let preDraw = try await currentDrawers(kit, handle, now: now)
        #expect(preDraw.count == 1, "estate must have exactly one drawer before export")

        // 2. Export — writes the drawer to vault at a deterministic path, stamping
        //    moot_id = drawer.lineageID in the frontmatter.
        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        try await bridge.export(estate: handle, to: vault, scope: .believed, now: now)
        // Locate the exported file.
        let exportedFile = try #require(firstMDFile(in: vault),
                                        "export must have produced at least one .md file")

        // 3. Edit the file IN PLACE — same vault path, body appended.
        let raw = try String(contentsOf: exportedFile, encoding: .utf8)
        try (raw + "\nAppended edit for round-trip regression test.")
            .write(to: exportedFile, atomically: true, encoding: .utf8)

        // 4. Re-import. The path-identity discriminator must recognise that the
        //    note at the same export path is a legitimate round-trip edit and allow
        //    the supersession, not create a new drawer.
        let report = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(report.drawersUpdated == 1,
                "round-trip edit must supersede the existing drawer (drawersUpdated=1)")
        #expect(report.drawersWritten == 0,
                "round-trip edit must not create a duplicate (drawersWritten=0)")

        let postDraw = try await currentDrawers(kit, handle, now: now)
        #expect(postDraw.count == 1,
                "estate must still have exactly one drawer after a round-trip edit")
        let updatedContent = try #require(postDraw.first).content
        #expect(updatedContent.hasSuffix("Appended edit for round-trip regression test."),
                "superseded drawer must carry the edited body")
    }

    /// Pins the boundary of the moot_id lineage-hijack guard: the same-path case,
    /// where the guard allows a hijack.
    ///
    /// **This test documents a known limitation. It is NOT a defence, and a
    /// passing run is NOT evidence that same-path spoofing is blocked.** It
    /// asserts the behaviour that actually ships: a note at the lineage's own
    /// expected export path, carrying that lineage's `moot_id` with a changed
    /// body, keeps the claimed lineage and supersedes the drawer.
    ///
    /// That is deliberate, and it cannot be fixed by a better discriminator.
    /// Such a file is byte-for-byte indistinguishable from a legitimate
    /// round-trip edit — the user exports, edits in Obsidian, re-imports — which
    /// is the whole point of the round-trip feature `samepathRoundTripEditSupersedes`
    /// exists to protect. Any check that rejected this note would break that
    /// feature or give false assurance.
    ///
    /// The three sibling tests in VaultBridgeTests+MootIDHijack.swift (`mootIDHijackGuardBlocksBodyReplacement`
    /// and its confirmed/restricted variants) pin the other side of the same
    /// boundary: a hostile note at a FOREIGN path is refiled under its own FNV
    /// lineage and the victim is untouched. Read the four together — they are
    /// the guard's actual perimeter.
    @Test("same-path note claiming a lineage with changed content keeps that lineage — the hijack guard's known limit, not a defence")
    func samepathHostileContentIsIndistinguishableFromLegitimateEdit() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        // 1. Capture the victim drawer normally, so its lineageID is random
        //    (not FNV-derived) — the same shape a real user's drawer has.
        let victimContent = "Victim body: the content a hostile same-path note will replace."
        let victim = try await kit.capture(handle, CaptureFrame(
            content: victimContent,
            channel: .typed,
            room: "samepath-hijack",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "owner",
            embeddingModelID: "test-v1"), now: Date(timeIntervalSince1970: 1_750_000_000))

        // 2. Export. This is what makes the attack possible at all: it writes the
        //    drawer to a deterministic vault path and stamps moot_id =
        //    victim.lineageID into the frontmatter, so both the path and the UUID
        //    become predictable to anyone who can read the vault.
        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        try await bridge.export(estate: handle, to: vault, scope: .believed, now: now)
        let exportedFile = try #require(firstMDFile(in: vault),
                                        "export must have produced at least one .md file")

        // 3. Replace the BODY in place, leaving the exported frontmatter — and
        //    therefore the victim's moot_id — untouched. This is the hostile
        //    note: planted at the victim's own export path, claiming the
        //    victim's lineage, carrying attacker content.
        let raw = try String(contentsOf: exportedFile, encoding: .utf8)
        let victimRange = try #require(raw.range(of: victimContent),
                                       "exported note must carry the victim body verbatim")
        let hostileBody = "Attacker-controlled replacement planted at the victim's export path."
        try raw.replacingCharacters(in: victimRange, with: hostileBody)
            .write(to: exportedFile, atomically: true, encoding: .utf8)

        // 4. Re-import.
        let report = try await bridge.importVault(at: vault, into: handle, now: now)

        // 5. CURRENT, SHIPPING BEHAVIOUR — the guard does not fire. The note's
        //    stableSourceKey equals the key recomputed for the claimed lineage,
        //    so isPathForeign is false, the FNV rewrite is skipped, and the
        //    import is processed as an ordinary update.
        #expect(report.drawersUpdated == 1,
                "same-path note with a changed body is accepted as an update (drawersUpdated=1)")
        #expect(report.drawersWritten == 0,
                "same-path note is not isolated into a new drawer (drawersWritten=0)")

        let after = try await currentDrawers(kit, handle, now: now)
        #expect(after.count == 1,
                "estate holds one drawer — the victim lineage was superseded, not duplicated")
        let survivor = try #require(after.first)
        #expect(survivor.lineageID == victim.lineageID,
                "the CLAIMED lineage is retained: the moot_id claim was not rejected")
        #expect(survivor.content.contains(hostileBody),
                "the victim's active body is now the attacker's content — this is the limitation")
    }
}
