// VaultToolsTests+Reconcile.swift: export then reconcile reports drift (none, one edited note, added and deleted) without
// actioning it.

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
    // MARK: - Reconcile / drift

    @Test func reconcileAfterExportWithNoEditsReportsZeroDrift() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-nodrift"))
        try await captureVaultNote(kit, handle, content: "Phenol notes.", room: "chem")
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        defer { try? FileManager.default.removeItem(at: vault) }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        _ = try await runExportAndAwait(vault: vault, via: dispatcher)
        let result = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: vaultArgs(["vaultPath": vault.path]))
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["added"] == .array([]))
        #expect(data["modified"] == .array([]))
        #expect(data["deleted"] == .array([]))
    }

    @Test func reconcileAfterEditingOneNoteFlagsExactlyThatFile() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-edit"))
        try await captureVaultNote(kit, handle, content: "Original aniline note.", room: "chem")
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        defer { try? FileManager.default.removeItem(at: vault) }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Wait for the export Task to finish so the manifest is readable.
        _ = try await runExportAndAwait(vault: vault, via: dispatcher)

        // Find the single exported note and append a byte to it.
        let manifest = try #require(try VaultExportManifest.read(vaultURL: vault))
        #expect(manifest.files.count == 1)
        let notePath = try #require(manifest.files.keys.first)
        let noteURL = vault.appendingPathComponent(notePath)
        let original = try String(contentsOf: noteURL, encoding: .utf8)
        try (original + "\nedited.").write(to: noteURL, atomically: true, encoding: .utf8)

        let result = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: vaultArgs(["vaultPath": vault.path]))
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        // Exactly that file is modified; nothing added or deleted.
        #expect(data["added"] == .array([]))
        #expect(data["modified"] == .array([.string(notePath)]))
        #expect(data["deleted"] == .array([]))
        #expect(data["applied"] == nil)
        // A candidate is returned for the modified file (return-only seam).
        let stableKey = notePath.hasSuffix(".md")
            ? String(notePath.dropLast(3)) : notePath
        let candidates = try #require(data["candidates"]?.arrayValue)
        #expect(candidates.count == 1)
        #expect(candidates[0].objectValue?["stable_source_key"] == .string(stableKey))
        #expect(candidates[0].objectValue?["vault_path"] == .string(notePath))
    }

    @Test func reconcileReportsAddedAndDeletedWithoutActioning() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-adddel"))
        try await captureVaultNote(kit, handle, content: "Keep me.", room: "chem")
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        defer { try? FileManager.default.removeItem(at: vault) }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Wait for the export Task to finish so the manifest is readable.
        _ = try await runExportAndAwait(vault: vault, via: dispatcher)

        // Delete the exported note, add a brand-new untracked note.
        let manifest = try #require(try VaultExportManifest.read(vaultURL: vault))
        let exportedNote = try #require(manifest.files.keys.first)
        try FileManager.default.removeItem(
            at: vault.appendingPathComponent(exportedNote))
        let newNote = vault.appendingPathComponent("Fresh/New.md")
        try FileManager.default.createDirectory(
            at: newNote.deletingLastPathComponent(), withIntermediateDirectories: true)
        try "A new untracked note.".write(to: newNote, atomically: true, encoding: .utf8)

        let result = try await dispatcher.dispatch(
            name: "moot_vault_reconcile", arguments: vaultArgs(["vaultPath": vault.path]))
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["added"] == .array([.string("Fresh/New.md")]))
        #expect(data["modified"] == .array([]))
        #expect(data["deleted"] == .array([.string(exportedNote)]))
        // The deleted drawer is still believed — reconcile actioned nothing.
        let drawers = try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: pinnedCaptureInstant)
        #expect(drawers.count == 1)
    }
}
