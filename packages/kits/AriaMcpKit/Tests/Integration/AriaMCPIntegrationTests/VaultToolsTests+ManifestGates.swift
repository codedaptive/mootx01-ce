// VaultToolsTests+ManifestGates.swift: after an export, a foreign note, a legacy manifest and a missing v2 hash surface for
// review, and apply imports only the surfaced set.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import VaultKit
import AriaMCPTestSupport
@testable import AriaMCP

extension VaultToolsTests {
    // MARK: - Reconcile apply on a fresh export ingests foreign vault notes

    /// Reconcile apply=true on a fresh export ingests a foreign vault note.
    ///
    /// The manifest stamps ONLY the paths the export wrote (its certification
    /// receipt). A foreign note therefore carries no stamp, is classified "added"
    /// (changed / needs review), and is surfaced as a candidate — visible in the
    /// drift report rather than silently swept in by a hidden missing-set. Guards
    /// against silent data loss: a whole-disk stamp would certify a foreign note
    /// as agreeing with the estate, and it would never be imported.
    ///
    /// Scenario:
    ///   1. Fresh bare estate (no captured notes).
    ///   2. A "foreign" note is written manually to the vault directory —
    ///      simulating a pre-existing Obsidian note that predates the estate.
    ///   3. vault_export: the bridge exports zero estate notes (estate is
    ///      bare); the manifest stamps zero paths (nothing was written, so
    ///      nothing can be certified as agreeing with the estate).
    ///   4. vault_reconcile apply=true: ForeignNote.md has no stamp →
    ///      1 added → surfaced as a candidate and imported.
    ///
    /// Assertion is RETRIEVABILITY (kit.recall returns 1 drawer), not just
    /// the receipt data. Retrievability proves the drawer landed in the estate;
    /// an import report proves only that an import ran.
    @Test func reconcileApplyAfterFreshExportIngestsForeignNote() async throws {
        let kit = GeniusLocusKit()
        // Bare estate: no notes captured — nothing for the export to write.
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-foreign-note-regression"))
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        // Create the vault directory explicitly so ForeignNote.md can be written
        // before vault_export runs.
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: vault) }

        // Write the foreign note BEFORE export. It lives in the vault but the
        // estate has never seen it — no capture, no prior import.
        let foreignNote = vault.appendingPathComponent("ForeignNote.md")
        try "# Foreign note\n\nThis note exists in the vault but not in the estate.".write(
            to: foreignNote, atomically: true, encoding: .utf8)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Export on the bare estate. It writes zero notes from the estate (no
        // captures), so the manifest stamps zero paths — ForeignNote.md is
        // NOT certified and must surface on reconcile.
        _ = try await runExportAndAwait(vault: vault, via: dispatcher)

        // Pre-condition: estate is still empty. Export reads from the estate and
        // writes to the vault — it does not read from the vault and write to the
        // estate. The foreign note has not been imported.
        let before = try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: pinnedCaptureInstant)
        #expect(before.count == 0)

        // Reconcile apply=true. ForeignNote.md carries no stamp (the export
        // wrote nothing), so it is classified "added" — surfaced in the
        // drift report as a candidate and imported by apply.
        let applyResult = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: reconcileArgs(vaultPath: vault.path, apply: true))
        let data = try #require(applyResult.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)

        // Primary assertion: retrievability from the estate. This distinguishes
        // content-landed from command-succeeded — an import report proves an
        // import ran; kit.recall confirms the drawer is in the estate.
        let after = try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: pinnedCaptureInstant)
        #expect(after.count == 1, "ForeignNote.md must be retrievable from the estate after reconcile apply; got \(after.count) drawers")

        // Secondary assertions: the foreign note is SURFACED (added), not
        // silently swept in — the review gate sees it.
        #expect(data["added"] == .array([.string("ForeignNote.md")]),
                "ForeignNote.md must surface as added — it carries no certification stamp")
        #expect(data["modified"] == .array([]))
        #expect(data["deleted"] == .array([]))
        #expect(data["applied"] == nil)
    }

    // MARK: - Legacy manifest and review gate

    /// Legacy manifest, part 2 — the full silent-divergence scenario: the
    /// estate's record and the vault note differ under a reset legacy manifest.
    /// The note is surfaced, apply imports it (the estate learns the edit), and
    /// the legacy manifest is left unchanged, so the note surfaces again on a
    /// second reconcile (`candidate_count` 1).
    @Test func legacyManifestModifiedNoteIsSurfacedAndApplyImportsIt() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-legacy-apply"))
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        defer { try? FileManager.default.removeItem(at: vault) }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Estate holds one note; export writes it (v2 manifest, correct).
        try await captureVaultNote(kit, handle, content: "Original benzene content.", room: "chem")
        _ = try await runExportAndAwait(vault: vault, via: dispatcher)
        let v2Manifest = try #require(try VaultExportManifest.read(vaultURL: vault))
        let notePath = try #require(v2Manifest.files.keys.first)

        // The user edits the note on disk — estate and vault now diverge.
        let noteURL = vault.appendingPathComponent(notePath)
        let original = try String(contentsOf: noteURL, encoding: .utf8)
        try (original + "\nedited after reset.").write(
            to: noteURL, atomically: true, encoding: .utf8)

        // A legacy reset with an independently specified old hash.
        let encodedPath = String(decoding: try JSONEncoder().encode(notePath), as: UTF8.self)
        let reset = #"{"exportedAt":"2026-01-01T00:00:00Z","noteCount":2,"files":{"orphan.md":{"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},"#
            + encodedPath + #":{"sha256":"0000000000000000000000000000000000000000000000000000000000000000"}}}"#
        try Data(reset.utf8).write(to: vault.appendingPathComponent(VaultExportManifest.relativePath))

        // Apply: the legacy classification surfaces the note and imports it.
        let applyResult = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: reconcileArgs(vaultPath: vault.path, apply: true))
        let data = try #require(applyResult.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["added"] == .array([]))
        #expect(data["modified"] == .array([.string(notePath)]))
        let candidates = try #require(data["candidates"]?.arrayValue)
        #expect(candidates.count == 1)
        #expect(candidates[0].objectValue?["vault_path"] == .string(notePath))
        let importReport = try #require(data["import_report"]?.objectValue)
        #expect(importReport["drawers_updated"] == .integer(1),
                "The edited note must supersede the estate's record")

        // The estate learned the edit.
        let drawers = try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full), now: pinnedCaptureInstant)
        #expect(drawers.count == 1)
        #expect(drawers.first?.content.contains("edited after reset") == true,
                "Estate content must carry the vault edit after apply")

        #expect(try Data(contentsOf: vault.appendingPathComponent(VaultExportManifest.relativePath)) == Data(reset.utf8))
        let second = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: vaultArgs(["vaultPath": vault.path]))
        let secondData = try #require(second.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(secondData["candidate_count"] == .integer(1))
        #expect(secondData["missing_count"] == .integer(0))
    }

    /// Legacy manifest, part 3: a note with NO manifest entry
    /// (hash missing under a v2 manifest) classifies as added — changed /
    /// needs review — never silently "unchanged".
    @Test func v2ManifestMissingHashClassifiesAsChanged() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-missing-hash"))
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        defer { try? FileManager.default.removeItem(at: vault) }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        try await captureVaultNote(kit, handle, content: "Stamped note.", room: "chem")
        _ = try await runExportAndAwait(vault: vault, via: dispatcher)

        // A note the export did not write → no stamp → must surface.
        let unstamped = vault.appendingPathComponent("Unstamped.md")
        try "# Never certified".write(to: unstamped, atomically: true, encoding: .utf8)

        let result = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: vaultArgs(["vaultPath": vault.path]))
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["added"] == .array([.string("Unstamped.md")]))
        #expect(data["modified"] == .array([]))
        let candidates = try #require(data["candidates"]?.arrayValue)
        #expect(candidates.count == 1)
        #expect(candidates[0].objectValue?["stable_source_key"] == .string("Unstamped"))
        #expect(candidates[0].objectValue?["vault_path"] == .string("Unstamped.md"))
    }

    /// Apply operates only on the surfaced
    /// import set. The dry-run lists the full set (candidates ∪ missing) an
    /// apply over the same state imports; an apply invoked without any prior
    /// dry-run imports exactly that same recomputed set — nothing that the
    /// review step would not have listed. Cross-estate export→reconcile is
    /// the canonical missing-set case: the manifest certifies estate A's
    /// agreement, estate B lacks every note.
    @Test func applyImportsOnlyTheSurfacedSetCrossEstate() async throws {
        let kit = GeniusLocusKit()
        let handleA = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-gate-src"))
        try await captureVaultNote(kit, handleA, content: "Gate note content.", room: "chem")
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        defer { try? FileManager.default.removeItem(at: vault) }
        _ = try await runExportAndAwait(vault: vault, via: ToolDispatcher(kit: kit, handle: handleA))
        let manifest = try #require(try VaultExportManifest.read(vaultURL: vault))
        let notePath = try #require(manifest.files.keys.first)

        // Estate B: holds nothing. The note is stamped (certified against A)
        // so it is NOT a candidate — it is exactly a missing-set member.
        let handleB = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-gate-dst"))
        let dispatcherB = ToolDispatcher(kit: kit, handle: handleB)

        // Dry-run surfaces the missing note without importing it.
        let dryResult = try await dispatcherB.dispatch(
            name: "moot_vault_reconcile", arguments: vaultArgs(["vaultPath": vault.path]))
        let dryData = try #require(dryResult.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(dryData["added"] == .array([]))
        #expect(dryData["modified"] == .array([]))
        #expect(dryData["deleted"] == .array([]))
        #expect(dryData["missing"] == .array([.string(notePath)]))
        #expect(dryData["import_set_count"] == .integer(1))
        #expect(dryData["candidate_count"] == .integer(0))
        #expect(dryData["missing_count"] == .integer(1))
        let beforeApply = try await kit.recall(
            handleB, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: pinnedCaptureInstant)
        #expect(beforeApply.isEmpty, "dry-run must not import")

        // Apply (no prior dry-run required — the gate is the deterministic
        // recompute): imports exactly the same surfaced set.
        let applyResult = try await dispatcherB.dispatch(
            name: "moot_vault_reconcile", arguments: reconcileArgs(vaultPath: vault.path, apply: true))
        let applyData = try #require(applyResult.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(applyData["missing"] == .array([.string(notePath)]))
        #expect(applyData["import_set_count"] == .integer(1))
        let importReport = try #require(applyData["import_report"]?.objectValue)
        #expect(importReport["drawers_written"] == .integer(1))

        // Retrievability: the note landed in estate B.
        let afterApply = try await kit.recall(
            handleB, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: pinnedCaptureInstant)
        #expect(afterApply.count == 1)

        // Convergence: a second dry-run over B surfaces nothing.
        let second = try await dispatcherB.dispatch(
            name: "moot_vault_reconcile", arguments: vaultArgs(["vaultPath": vault.path]))
        let secondData = try #require(second.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(secondData["import_set_count"] == .integer(0), "Import set must be empty after apply")
    }
}
