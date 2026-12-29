// VaultToolsTests+ReconcileApply.swift: reconcile apply=true imports the modified and added candidates only; the default
// dry run and deleted notes never touch the estate.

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
    // MARK: - Reconcile apply path

    @Test func reconcileApplyReplyCarriesCandidatesAndImportReport() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-apply-reply"))
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: vault) }
        try Data("# Fresh.md\n\nfresh apply note\n".utf8).write(to: vault.appendingPathComponent("Fresh.md"))
        try VaultExportManifest.merge([:], stampedAt: Date(timeIntervalSince1970: 0), vaultURL: vault)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let result = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: reconcileArgs(vaultPath: vault.path, apply: true))
        #expect(result.objectValue?["isError"] == .bool(false))
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"])
        let fields = try #require(data.objectValue)
        #expect(fields["added"] == .array([.string("Fresh.md")]))
        #expect(fields["modified"] == .array([]))
        #expect(fields["deleted"] == .array([]))
        #expect(fields["missing"] == .array([]))
        #expect(fields["candidate_count"] == .integer(1))
        #expect(fields["import_set_count"] == .integer(1))
        #expect(fields["candidates"] == .array([.object([
            "stable_source_key": .string("Fresh"),
            "vault_path": .string("Fresh.md"),
            "sha256": .string("d37ae96c648bda166562b424f7ada8a1dcd77887fca9cd2098c2fef090e672a6"),
        ])]))
        #expect(fields["import_report"] == .object([
            "drawers_written": .integer(1), "drawers_updated": .integer(0),
            "items_skipped": .integer(0), "tunnels_created": .integer(0),
            "fdc_classified": .integer(0), "fdc_unclassified": .integer(1),
            "drawers_skipped_unchanged": .integer(0), "drawers_skipped_tombstoned": .integer(0),
        ]))
        let registry = AriaV2SelectedCatalog.registry(environment: [:])
        let operation = try #require(registry.operations.first { $0.publicName == "moot_vault_reconcile" })
        let schema = try #require(operation.projection.outputSchema.objectValue?["properties"]?.objectValue?["data"])
        validateJSONSchema(data, schema: schema, path: "data")
    }

    @Test func reconcileApplyActionsModifiedNoteIntoEstate() async throws {
        // Verify the reconcile→apply round-trip: export, edit one note on
        // disk, then reconcile apply=true — the edit must land in the estate.
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-apply-modified"))
        try await captureVaultNote(kit, handle, content: "Aniline original.", room: "chem")
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        defer { try? FileManager.default.removeItem(at: vault) }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Export so the manifest is stamped and the note file exists on disk.
        _ = try await runExportAndAwait(vault: vault, via: dispatcher)

        // Snapshot the drawer count in the estate before the edit.
        let preRecall = try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: pinnedCaptureInstant)
        let preCount = preRecall.count

        // Edit the exported note on disk — this creates a modified candidate.
        let manifest = try #require(try VaultExportManifest.read(vaultURL: vault))
        let notePath = try #require(manifest.files.keys.first)
        let noteURL = vault.appendingPathComponent(notePath)
        let original = try String(contentsOf: noteURL, encoding: .utf8)
        try (original + "\nAdded in reconcile-apply test.").write(
            to: noteURL, atomically: true, encoding: .utf8)

        // Dry-run first: must report 1 modified, write nothing.
        let dryResult = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: reconcileArgs(vaultPath: vault.path))
        let dryData = try #require(dryResult.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(dryData["modified"] == .array([.string(notePath)]))
        #expect(dryData["applied"] == nil)
        // Estate unchanged after dry-run.
        let midRecall = try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: pinnedCaptureInstant)
        #expect(midRecall.count == preCount)

        // Apply mode: the modified note must be imported into the estate.
        let applyResult = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: reconcileArgs(vaultPath: vault.path, apply: true))
        let applyData = try #require(applyResult.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(applyData["modified"] == .array([.string(notePath)]))
        #expect(applyData["applied"] == nil)
        // The import reports drawers_updated=1 (the same stableSourceKey
        // already exists in the estate from the original capture).
        let importReport = try #require(applyData["import_report"]?.objectValue)
        #expect(importReport["drawers_updated"] == .integer(1))
        #expect(importReport["drawers_written"] == .integer(0))
    }

    @Test func reconcileApplyAddedNoteWritesNewDrawer() async throws {
        // A new vault note not present in the estate must be written when apply=true.
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-apply-added"))
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: vault) }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Export an empty vault so the manifest exists.
        _ = try await runExportAndAwait(vault: vault, via: dispatcher)

        // Add a brand-new note to the vault directory after the export.
        let newNote = vault.appendingPathComponent("NewSection/Added.md")
        try FileManager.default.createDirectory(
            at: newNote.deletingLastPathComponent(), withIntermediateDirectories: true)
        try "# Added note\n\nContent added after export.".write(
            to: newNote, atomically: true, encoding: .utf8)

        // Apply: the new note must be written into the estate.
        let applyResult = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: reconcileArgs(vaultPath: vault.path, apply: true))
        let data = try #require(applyResult.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["added"] == .array([.string("NewSection/Added.md")]))
        #expect(data["modified"] == .array([]))
        #expect(data["deleted"] == .array([]))
        #expect(data["applied"] == nil)
        let importReport = try #require(data["import_report"]?.objectValue)
        #expect(importReport["drawers_written"] == .integer(1))

        // Estate now contains the new drawer.
        let postRecall = try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: pinnedCaptureInstant)
        #expect(postRecall.count == 1)
    }

    @Test func reconcileApplyActionsCandidatesOnlyNotFullVault() async throws {
        // apply=true must import only the M candidates, not the full N-note vault.
        // With 10 notes captured, exported, and 1 modified on disk, drawers_updated
        // must be exactly 1 — not 10.
        //
        // The drawers_skipped_unchanged assertion below is what makes this a
        // proof of WORK DONE rather than of outcome. Importing the whole vault
        // and letting idempotence sort it out also yields drawers_updated: 1 —
        // it reads the other nine, finds them identical, and reports
        // drawers_skipped_unchanged: 9. Only the narrowed import leaves that
        // count at zero, because those nine are never read from disk.
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-apply-10notes"))
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        defer { try? FileManager.default.removeItem(at: vault) }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Capture 10 distinct notes into the estate first, then export them to
        // the vault. Export writes the notes on disk and stamps the manifest.
        for i in 1...10 {
            try await captureVaultNote(kit, handle, content: "Content for note \(i).", room: "multi")
        }
        _ = try await runExportAndAwait(vault: vault, via: dispatcher)

        // Snapshot drawer count: 10 from the captures above.
        let preRecall = try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: pinnedCaptureInstant)
        #expect(preRecall.count == 10)

        // Edit exactly one vault note on disk to create a single modified candidate.
        let manifest = try #require(try VaultExportManifest.read(vaultURL: vault))
        #expect(manifest.files.count == 10)
        let firstPath = try #require(manifest.files.keys.sorted().first)
        let editedURL = vault.appendingPathComponent(firstPath)
        let original = try String(contentsOf: editedURL, encoding: .utf8)
        try (original + "\nEdited for apply-only test.").write(
            to: editedURL, atomically: true, encoding: .utf8)

        // Dry-run confirms exactly 1 modified candidate.
        let dryResult = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: reconcileArgs(vaultPath: vault.path))
        let dryData = try #require(dryResult.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(dryData["modified"] == .array([.string(firstPath)]))

        // Apply: only the 1 modified note must be actioned.
        let applyResult = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: reconcileArgs(vaultPath: vault.path, apply: true))
        let applyData = try #require(applyResult.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(applyData["modified"] == .array([.string(firstPath)]))
        #expect(applyData["applied"] == nil)
        // drawers_updated must be 1 (the single modified candidate), not 10
        // (the full vault). drawers_written must be 0.
        let importReport = try #require(applyData["import_report"]?.objectValue)
        #expect(importReport["drawers_updated"] == .integer(1))
        #expect(importReport["drawers_written"] == .integer(0))
        // The narrowing proof: the nine unchanged notes are already held by the
        // estate, so they are never read and never reach the content check.
        #expect(importReport["drawers_skipped_unchanged"] == .integer(0))

        // The estate still has 10 drawers — no new ones were created.
        let postRecall = try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: pinnedCaptureInstant)
        #expect(postRecall.count == 10)
    }

    @Test func reconcileApplyDryRunDefaultLeavesEstateUnchanged() async throws {
        // Calling reconcile without apply (or apply=false) never touches the estate,
        // even when candidates exist.
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-dryrun-default"))
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: vault) }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Export empty vault, then add a note — there is now 1 candidate.
        _ = try await runExportAndAwait(vault: vault, via: dispatcher)
        let note = vault.appendingPathComponent("DryRun.md")
        try "# Dry run note".write(to: note, atomically: true, encoding: .utf8)

        // Reconcile with no apply argument — dry-run.
        let result = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: reconcileArgs(vaultPath: vault.path))
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["added"] == .array([.string("DryRun.md")]))
        #expect(data["modified"] == .array([]))
        #expect(data["deleted"] == .array([]))
        #expect(data["applied"] == nil)
        #expect(data["import_report"] == nil)

        // Estate must be unchanged — no drawers written.
        let recall = try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: pinnedCaptureInstant)
        #expect(recall.count == 0)
    }

    @Test func reconcileApplyDeletedFilesAreNeverActioned() async throws {
        // Deleted vault notes are always reported only. Even with apply=true,
        // no drawer is expunged from the estate.
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-apply-deleted"))
        try await captureVaultNote(kit, handle, content: "Keep this drawer.", room: "chem")
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        defer { try? FileManager.default.removeItem(at: vault) }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Export so the note exists, then delete it from disk.
        _ = try await runExportAndAwait(vault: vault, via: dispatcher)
        let manifest = try #require(try VaultExportManifest.read(vaultURL: vault))
        let notePath = try #require(manifest.files.keys.first)
        try FileManager.default.removeItem(at: vault.appendingPathComponent(notePath))

        // apply=true: deleted file must NOT expunge the drawer.
        let applyResult = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: reconcileArgs(vaultPath: vault.path, apply: true))
        let data = try #require(applyResult.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["added"] == .array([]))
        #expect(data["modified"] == .array([]))
        #expect(data["deleted"] == .array([.string(notePath)]))
        #expect(data["applied"] == nil)

        // The drawer is still believed in the estate.
        let recall = try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: pinnedCaptureInstant)
        #expect(recall.count == 1)
    }
}
