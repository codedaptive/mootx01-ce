// VaultToolsJobIntegrationTests.swift
//
// Integration tests of the moot_vault_* tools that wait for a background
// export or import job to finish: export→status, the import round trip,
// export→reconcile drift and the reconcile apply path, the legacy and v2
// manifest gates after an export, and the import/export job lifecycle (skip
// counts, failure, the job cap after a directory-named `.md` vault). Each one
// launches a real background Task that drives VaultBridge and polls
// moot_vault_job every 100 ms on the real clock until the job leaves
// "running", so it waits on a real clock and a real background job: it is
// integration, not unit. The tests that need no running job are in the unit target
// (Tests/AriaMCPTests/VaultToolsTests.swift, VaultToolsTests+ReconcileAndLaunch.swift
// and VaultToolsTests+JobCapAndPaths.swift).
//
// This file holds export→status and the import round trip; the rest are in
// VaultToolsTests+Reconcile, +ReconcileApply, +ManifestGates and +JobLifecycle,
// with the shared helpers in VaultToolsTests+Support.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import VaultKit
import AriaMCPTestSupport
@testable import AriaMCP

/// `.serialized`: every dispatch case opens live in-memory estates and
/// touches the filesystem — same discipline as LensToolsTests.
@Suite("Vault tools", .serialized, .scratchDirectory)
struct VaultToolsTests {

    // MARK: - Export → status

    @Test func exportStampsManifestAndStatusReportsIt() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-export"))
        try await captureVaultNote(kit, handle, content: "Benzene is aromatic.", room: "chem")
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        defer { try? FileManager.default.removeItem(at: vault) }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // status before export: no manifest.
        let preResult = try await dispatcher.dispatch(
            name: "moot_vault_status", arguments: vaultArgs(["vaultPath": vault.path]))
        let preObj = try #require(preResult.objectValue)
        #expect(preObj["isError"] == .bool(false))
        let preData = try #require(preObj["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(preData["manifest_present"] == .bool(false))

        // export starts the background Task; poll via moot_vault_job to completion.
        let exportData = try await runExportAndAwait(vault: vault, via: dispatcher)
        #expect(exportData["export"]?.objectValue?["note_count"] == .integer(1))

        // The sidecar manifest exists at the hidden path.
        let manifestURL = vault.appendingPathComponent(VaultExportManifest.relativePath)
        #expect(FileManager.default.fileExists(atPath: manifestURL.path))

        // status after export: manifest present, one note.
        let postResult = try await dispatcher.dispatch(
            name: "moot_vault_status", arguments: vaultArgs(["vaultPath": vault.path]))
        let postData = try #require(postResult.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(postData["manifest_present"] == .bool(true))
        #expect(postData["note_count"] == .integer(1))
    }

    // MARK: - Import round-trip

    @Test func exportThenImportIntoFreshEstateRoundTrips() async throws {
        let kit = GeniusLocusKit()
        let handleA = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-src"))
        try await captureVaultNote(kit, handleA, content: "Toluene is a solvent.", room: "chem")
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        defer { try? FileManager.default.removeItem(at: vault) }

        let dispatcherA = ToolDispatcher(kit: kit, handle: handleA)
        // Wait for the async export to finish so the vault files exist.
        _ = try await runExportAndAwait(vault: vault, via: dispatcherA)

        // Import the produced vault into a fresh estate.
        let handleB = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-dst"))
        let dispatcherB = ToolDispatcher(kit: kit, handle: handleB)
        let importLaunch = try await dispatcherB.dispatch(
            name: "moot_vault_import", arguments: vaultArgs(["vaultPath": vault.path]))
        let importJobID = try extractJobID(from: importLaunch)
        // Wait for the background import Task to finish (includes kit.capture warm-up).
        let importData = try await waitForJob(id: importJobID, via: dispatcherB)
        #expect(importData["status"] == .string("complete"))
        #expect(importData["import"]?.objectValue?["drawers_written"] == .integer(1))
    }
}
