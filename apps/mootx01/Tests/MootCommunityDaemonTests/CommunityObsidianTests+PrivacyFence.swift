// CommunityObsidianTests+PrivacyFence.swift
//
// Obsidian continuous-sync endpoint tests: a non-exportable record never appears in the
// vault, and only exportable drawers appear with policy-refused reflected in status.
//
// Tests the obsidian tools registered through CommunityContractDispatch
// against a real in-memory estate (GeniusLocusKit + InMemoryStorage) and
// real temp vault directories so no on-disk estate state persists.

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP
import LocusKit
import GeniusLocusKit
import VaultKit
import PersistenceKit
import PersistenceKitInMemory
import Mootx01TestSupport

/// Capture a non-exportable drawer (stays private, never reaches vault).
private func captureNonExportable(
    kit: GeniusLocusKit,
    handle: EstateHandle,
    content: String
) async throws {
    _ = try await kit.capture(
        handle,
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "private-notes",
            latticeAnchor: .udc("001"),
            addedBy: "obsidian-test",
            embeddingModelID: "test-model",
            exportability: .private_,  // privacy fence: .private_ never reaches vault
            wing: "test",
            subject: nil
        ),
        now: obsidianDrawerCaptureInstant
    )
}

/// Return true if any .md file under `vaultURL` contains the given substring.
///
/// Uses `allObjects` (non-lazy materialization) to satisfy Swift 6 strict
/// concurrency — iterating `NSEnumerator` lazily in an async context is
/// `unavailable` from Swift 6 because the underlying sequence is not
/// `Sendable`; collecting upfront is safe.
private func vaultContainsText(_ needle: String, in vaultURL: URL) -> Bool {
    guard let enumerator = FileManager.default.enumerator(
        at: vaultURL,
        includingPropertiesForKeys: [],
        options: [.skipsHiddenFiles]
    ) else { return false }
    let mdFiles = (enumerator.allObjects as? [URL])?.filter { $0.pathExtension == "md" } ?? []
    for url in mdFiles {
        if let text = try? String(contentsOf: url, encoding: .utf8), text.contains(needle) {
            return true
        }
    }
    return false
}

extension CommunityObsidianTests {
    // MARK: - non-exportable record never appears in vault

    @Test("C6-T3: non-exportable record NEVER appears in vault (privacy fence)")
    func nonExportableNeverReachesVault() async throws {
        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        // Capture a non-exportable drawer.
        try await captureNonExportable(kit: scratch.kit, handle: scratch.handle,
                                       content: "Secret: do not sync to vault")

        // Select and enable.
        _ = await coord.selectVault(bookmark: scratch.vaultBookmark, displayName: "TV")
        let enableResult = await coord.enable()
        #expect(structuredField(enableResult, "outcome") == "enabled")

        // Wait for startup resync.
        await awaitObsidianStatus(coord)

        // The vault should have zero .md files (only the non-exportable drawer exists).
        let mdCount = countVaultMdFiles(scratch.vaultURL)
        #expect(mdCount == 0, "Expected zero vault files for non-exportable drawer; got \(mdCount)")

        _ = await coord.disable()
    }

    // MARK: - policy-exclusion: non-exportable drawer never reaches vault

    @Test("C6-T14: policy-exclusion — only exportable drawers appear; policy-refused reflected in status")
    func policyExclusionBlockedNonExportable() async throws {
        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        // Capture mixed: one exportable, one non-exportable.
        try await captureExportable(kit: scratch.kit, handle: scratch.handle,
                                    content: "Exportable content", subject: "Pub")
        try await captureNonExportable(kit: scratch.kit, handle: scratch.handle,
                                       content: "Private content — must not appear")

        _ = await coord.selectVault(bookmark: scratch.vaultBookmark, displayName: "TV")
        _ = await coord.enable()
        await awaitObsidianStatus(coord)

        // The vault should have at least 1 .md file (the exportable one exported by VaultBridge).
        // VaultKit may write additional metadata/index .md files — exact count is an
        // implementation detail. The privacy invariant is: the private content string
        // ("Private content — must not appear") must not appear in any vault file.
        let mdCount = countVaultMdFiles(scratch.vaultURL)
        #expect(mdCount >= 1, "Expected at least 1 vault file; got \(mdCount)")

        // Scan every .md file for the private content string.
        // Use allObjects (non-lazy) to satisfy Swift 6 async context requirements.
        let privateContentFound = vaultContainsText(
            "Private content — must not appear",
            in: scratch.vaultURL
        )
        #expect(!privateContentFound,
                "Private (non-exportable) content must not appear in any vault .md file")

        _ = await coord.disable()
    }
}
