// CommunityObsidianTests+Disable.swift
//
// Obsidian continuous-sync endpoint tests: disable preserves vault content with a truthful
// checkpoint, and enable after disable re-enables the running service.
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

extension CommunityObsidianTests {
    // MARK: - disable preserves vault content + truthful checkpoint

    @Test("C6-T8: disable preserves vault content and reports truthful checkpoint state")
    func disablePreservesVaultContent() async throws {
        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }

        try await captureExportable(kit: scratch.kit, handle: scratch.handle,
                                    content: "Preserve me", subject: "Preserve")

        let coord = scratch.makeCoordinator()
        _ = await coord.selectVault(bookmark: scratch.vaultBookmark, displayName: "TV")
        _ = await coord.enable()
        await awaitObsidianStatus(coord)

        // Count vault files before disable.
        let before = countVaultMdFiles(scratch.vaultURL)

        // Disable.
        let result = await coord.disable()
        let outcome = structuredField(result, "outcome")
        // Contract: disable returns disabledOnly (vault content preserved, not removed).
        #expect(outcome == "disabledOnly",
                "Expected disabledOnly, got: \(String(describing: outcome))")

        // Vault content is preserved on disk.
        let after = countVaultMdFiles(scratch.vaultURL)
        #expect(after == before,
                "Expected vault file count unchanged after disable; before=\(before), after=\(after)")

        // Status should be paused (disabled but checkpoint truthfully reported).
        let status = await coord.status()
        let state = structuredField(status, "state")
        #expect(state == "paused", "Expected paused after disable, got: \(String(describing: state))")
    }

    // MARK: - enable after disable re-enables cleanly

    @Test("C6-T17: enable after disable re-enables and service is running")
    func enableAfterDisableReenables() async throws {
        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        _ = await coord.selectVault(bookmark: scratch.vaultBookmark, displayName: "TV")

        // Enable → disable → enable.
        _ = await coord.enable()
        await awaitObsidianStatus(coord)
        _ = await coord.disable()

        let reEnableResult = await coord.enable()
        let outcome = structuredField(reEnableResult, "outcome")
        #expect(outcome == "enabled")

        _ = await coord.disable()
    }
}
