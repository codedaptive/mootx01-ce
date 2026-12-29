// VaultToolsTests+JobLifecycle.swift: import and export jobs reach complete or failed, report their skip counts, and a
// directory-named `.md` vault does not exhaust the job cap.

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
    // MARK: - Async vault import jobs

    @Test func import_job_shows_complete_after_bridge_finishes() async throws {
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        // One valid note so there is something to import.
        try "# Test note\n\nAsync import content.".write(
            to: vault.appendingPathComponent("AsyncNote.md"), atomically: true, encoding: .utf8)
        defer { try? FileManager.default.removeItem(at: vault) }

        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-async-import-complete"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let launchResult = try await dispatcher.dispatch(
            name: "moot_vault_import", arguments: vaultArgs(["vaultPath": vault.path]))
        let jobID = try extractJobID(from: launchResult)

        // Poll until complete — first import call includes kit.capture
        // warm-up which can exceed a fixed sleep on a cold system.
        let data = try await waitForJob(id: jobID, via: dispatcher)
        #expect(data["status"] == .string("complete"))
        #expect(data["import"]?.objectValue?["drawers_written"]?.integerValue != nil)
    }

    @Test func import_job_shows_failed_on_bridge_error() async throws {
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        // Invalid UTF-8 bytes in a .md file: hashAllNotes reads as Data
        // (succeeds), but ObsidianAdapter.toIR reads as UTF-8 and throws,
        // so the background Task marks the job failed.
        try Data([0xFF, 0xFE]).write(
            to: vault.appendingPathComponent("invalid.md"), options: .atomic)
        defer { try? FileManager.default.removeItem(at: vault) }

        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-async-import-fail"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let launchResult = try await dispatcher.dispatch(
            name: "moot_vault_import", arguments: vaultArgs(["vaultPath": vault.path]))
        let jobID = try extractJobID(from: launchResult)

        // Poll until the background Task records the error.
        let data = try await waitForJob(id: jobID, via: dispatcher)
        #expect(data["status"] == .string("failed"))
        #expect(data["error"] == .string("The requested data-mobility operation is unavailable in the selected estate."))
    }

    // MARK: - Async vault export jobs

    @Test func export_job_shows_complete_after_bridge_finishes() async throws {
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        defer { try? FileManager.default.removeItem(at: vault) }

        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-async-export-complete"))
        try await captureVaultNote(kit, handle, content: "Completed export note.", room: "test")
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let launchResult = try await dispatcher.dispatch(
            name: "moot_vault_export", arguments: vaultArgs(["vaultPath": vault.path]))
        let jobID = try extractJobID(from: launchResult)

        // Poll until the background Task writes the vault and manifest.
        let data = try await waitForJob(id: jobID, via: dispatcher)
        #expect(data["status"] == .string("complete"))
        #expect(data["export"]?.objectValue?["note_count"]?.integerValue != nil)
    }

    // MARK: - vault_job surfaces skip counts

    /// An idempotent re-import must surface `drawers_skipped_unchanged` and
    /// `drawers_skipped_tombstoned` in the vault_job result so an all-zeros
    /// re-import reads as `drawers_skipped_unchanged: N`, not all-zeros silently.
    @Test(.timeLimit(.minutes(2))) func import_job_surfaces_skip_counts() async throws {
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        defer { try? FileManager.default.removeItem(at: vault) }

        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-skip-counts"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Export a real note so we have a real vault with notes.
        try await captureVaultNote(kit, handle, content: "Idempotency skip count test note.", room: "test")
        let exportResult = try await dispatcher.dispatch(
            name: "moot_vault_export", arguments: vaultArgs(["vaultPath": vault.path, "scope": "believed"]))
        let exportJobID = try extractJobID(from: exportResult)
        _ = try await waitForJob(id: exportJobID, via: dispatcher)

        // Second estate for re-import (fresh, so all notes land as written on first import).
        let handle2 = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-skip-counts-2"))
        let dispatcher2 = ToolDispatcher(kit: kit, handle: handle2)

        // First import into estate2 — should write drawers.
        let firstImport = try await dispatcher2.dispatch(
            name: "moot_vault_import", arguments: vaultArgs(["vaultPath": vault.path]))
        let firstJobID = try extractJobID(from: firstImport)
        let firstData = try await waitForJob(id: firstJobID, via: dispatcher2)
        let firstImportData = try #require(firstData["import"]?.objectValue)
        let firstWritten = try #require(firstImportData["drawers_written"]?.integerValue)
        #expect(firstWritten > 0, "first import must write the exported note")
        // Skip counts must be present in output (even if zero on first import).
        #expect(firstImportData["drawers_skipped_unchanged"]?.integerValue != nil,
                "vault_job result must include drawers_skipped_unchanged")
        #expect(firstImportData["drawers_skipped_tombstoned"]?.integerValue != nil,
                "vault_job result must include drawers_skipped_tombstoned")

        // Second import of same vault — content is identical, should skip unchanged.
        let secondImport = try await dispatcher2.dispatch(
            name: "moot_vault_import", arguments: vaultArgs(["vaultPath": vault.path]))
        let secondJobID = try extractJobID(from: secondImport)
        let secondData = try await waitForJob(id: secondJobID, via: dispatcher2)
        let secondImportData = try #require(secondData["import"]?.objectValue)
        let secondSkippedUnchanged = try #require(secondImportData["drawers_skipped_unchanged"]?.integerValue)
        let secondDrawersWritten = try #require(secondImportData["drawers_written"]?.integerValue)
        #expect(secondSkippedUnchanged > 0,
                "Re-import of an unchanged vault must report a nonzero unchanged skip count")
        #expect(secondDrawersWritten == 0,
                "Re-import of an unchanged vault must not write a duplicate drawer")
    }

    // MARK: - Availability hardening

    /// Availability: 4 consecutive imports into a vault that contains only a
    /// sub-directory named `directory.md` (no regular notes) must NOT exhaust the
    /// 4-slot concurrent-job cap. After all 4 complete, a 5th import to a valid
    /// vault must succeed.
    ///
    /// With the register-first ordering: `checkAndRegister` acquires the slot, then
    /// `hashAllNotes` runs. Because `hashAllNotes` skips non-regular `.md` entries,
    /// the directory is skipped and 0 notes are counted without throwing. The
    /// background `Task` completes the import (0 drawers), calls `complete()`,
    /// and releases the slot. No exhaustion occurs.
    ///
    /// The slot-release-on-throw guard in the selected-v2 import launch would
    /// fire if `hashAllNotes` threw — but for this case it does not throw because
    /// `hashAllNotes` skips the directory entry before attempting a read.
    @Test(.timeLimit(.minutes(3)))
    func import_cap_not_exhausted_after_directory_md_vault() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-cap-dirmd"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Vault whose only `.md` entry is a directory — not a real note.
        let problemVault = makeVaultScratchDir(in: ScratchDirectory.active)
        try FileManager.default.createDirectory(at: problemVault, withIntermediateDirectories: true)
        let dirMD = problemVault.appendingPathComponent("directory.md", isDirectory: true)
        try FileManager.default.createDirectory(at: dirMD, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: problemVault) }

        // 4 consecutive imports — each must start, complete (0 notes), and
        // release its slot via `complete()` inside the background Task.
        for i in 1...4 {
            let result = try await dispatcher.dispatch(
                name: "moot_vault_import",
                arguments: vaultArgs(["vaultPath": problemVault.path]))
            let jobID = try extractJobID(from: result)
            let data = try await waitForJob(id: jobID, via: dispatcher)
            #expect(data["status"] == .string("complete"), "Import \(i) must complete")
        }

        // A 5th import to a valid single-note vault must succeed — cap not exhausted.
        let validVault = makeVaultScratchDir(in: ScratchDirectory.active)
        try FileManager.default.createDirectory(at: validVault, withIntermediateDirectories: true)
        try "# Valid note\n\nContent.".write(
            to: validVault.appendingPathComponent("valid.md"), atomically: true, encoding: .utf8)
        defer { try? FileManager.default.removeItem(at: validVault) }

        let validResult = try await dispatcher.dispatch(
            name: "moot_vault_import",
            arguments: vaultArgs(["vaultPath": validVault.path]))
        let validJobID = try extractJobID(from: validResult)
        let validData = try await waitForJob(id: validJobID, via: dispatcher)
        #expect(validData["status"] == .string("complete"),
                "5th import must succeed (cap must not have been exhausted)")
        #expect(validData["import"]?.objectValue?["drawers_written"] == .integer(1),
                "Valid import must write the note")
    }
}
