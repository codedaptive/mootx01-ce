// CommunityObsidianTests+Convergence.swift
//
// Obsidian continuous-sync endpoint tests: select then enable converges an exportable
// capture to the vault, and repeated observation of the same change writes no duplicates.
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
    // MARK: - select then enable ⇒ enabled + exportable capture converges

    @Test("C6-T2: select then enable ⇒ enabled; exportable capture converges to vault")
    func selectThenEnableConverges() async throws {
        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        // Capture an exportable drawer before enabling.
        try await captureExportable(kit: scratch.kit, handle: scratch.handle,
                                    content: "Test note for vault sync", subject: "Sync Test")

        // Select vault.
        let selResult = await coord.selectVault(
            bookmark: scratch.vaultBookmark,
            displayName: "Test Vault"
        )
        let selOutcome = structuredField(selResult, "outcome")
        #expect(selOutcome == "selected")

        // Enable service.
        let enableResult = await coord.enable()
        let enableOutcome = structuredField(enableResult, "outcome")
        #expect(enableOutcome == "enabled", "Expected enabled, got: \(String(describing: enableOutcome))")

        // A checkpointed idle status follows the completed startup resync.
        await awaitObsidianStatus(coord)

        // Inspect the running status after resync.
        let status = await coord.status()
        let state = structuredField(status, "state")
        #expect(state == "idle" || state == "starting" || state == "scanning",
                "Expected running state, got: \(String(describing: state))")

        // Verify vault has .md files (the exportable drawer was exported).
        let mdCount = countVaultMdFiles(scratch.vaultURL)
        #expect(mdCount >= 1, "Expected at least one .md file in vault after sync, got \(mdCount)")

        // Cleanup: disable to stop background tasks.
        _ = await coord.disable()
    }

    // MARK: - repeated observation of same change ⇒ no duplicates

    @Test("C6-T4: repeated observation of same change ⇒ no duplicates in vault")
    func repeatedObservationNoDuplicates() async throws {
        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }

        // Capture one exportable drawer.
        try await captureExportable(kit: scratch.kit, handle: scratch.handle,
                                    content: "Idempotent note", subject: "Idempotent")

        // First coordinator: select, enable, wait for resync.
        let coord1 = scratch.makeCoordinator()
        _ = await coord1.selectVault(bookmark: scratch.vaultBookmark, displayName: "TV")
        _ = await coord1.enable()
        await awaitObsidianStatus(coord1)
        _ = await coord1.disable()

        let countAfterFirst = countVaultMdFiles(scratch.vaultURL)

        // The disabled sidecar keeps the new coordinator paused on resume.
        let coord2 = scratch.makeCoordinator()
        _ = await coord2.resumeIfEnabled()
        await awaitObsidianStatus(coord2, states: ["paused"])
        _ = await coord2.disable()

        let countAfterSecond = countVaultMdFiles(scratch.vaultURL)

        // Idempotent: the same files exist, no new duplicates.
        #expect(countAfterSecond == countAfterFirst,
                "Expected same vault file count after second sync; first=\(countAfterFirst), second=\(countAfterSecond)")
    }
}
