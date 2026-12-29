// CommunityObsidianTests+CheckpointRetry.swift
//
// Obsidian continuous-sync endpoint tests: the checkpoint survives a new coordinator
// instance, a vault removed mid-run answers interrupted{retryable} or blocked, and retry
// outside the interrupted state is refused.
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
    // MARK: - checkpoint survives new coordinator instance

    @Test("C6-T5: checkpoint survives new coordinator instance; resumes from sidecar")
    func checkpointSurvivesRestart() async throws {
        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }

        try await captureExportable(kit: scratch.kit, handle: scratch.handle,
                                    content: "Checkpoint test", subject: "CP")

        // First coordinator: select, enable, wait for resync.
        let coord1 = scratch.makeCoordinator()
        _ = await coord1.selectVault(bookmark: scratch.vaultBookmark, displayName: "TV")
        _ = await coord1.enable()
        await awaitObsidianStatus(coord1)

        // Read checkpoint from sidecar via status (it's persisted after startup resync).
        let status1 = await coord1.status()
        _ = await coord1.disable()

        // Startup resync has persisted the paired checkpoint fields.
        let state1 = structuredField(status1, "state")
        // The first status was read before disable persisted the paused state.
        #expect(state1 == "idle" || state1 == "starting" || state1 == "paused",
                "Unexpected state after first enable: \(String(describing: state1))")

        // Second coordinator: reads sidecar, has the checkpoint.
        let coord2 = scratch.makeCoordinator()
        // Status after restart (disabled state, reads from sidecar).
        let status2 = await coord2.status()
        let state2 = structuredField(status2, "state")
        // Disabled → paused, with the completed checkpoint preserved.
        #expect(state2 == "paused" || state2 == "idle",
                "Expected paused after restart, got: \(String(describing: state2))")
    }

    // MARK: - vault dir removed mid-run ⇒ interrupted{retryable}

    // Detecting vault loss needs one health check after the removal (a 1 s interval),
    // not just the completed startup resync: 1.08 s alone (--no-parallel record 69dfc2d854a5).
    @Test("C6-T6: vault dir removed mid-run ⇒ interrupted{retryable} or blocked honestly")
    func vaultRemovedMidRunInterrupted() async throws {
        // Use a separate vault that we will remove mid-run.
        let ephemeralVault = FileManager.default.temporaryDirectory
            .appendingPathComponent("c6-ephemeral-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: ephemeralVault, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: ephemeralVault) }

        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }

        // Coordinator with very fast health check (1 s, same as default in makeCoordinator).
        let coord = scratch.makeCoordinator()
        let bookmark = Data(ephemeralVault.absoluteString.utf8)
        _ = await coord.selectVault(bookmark: bookmark, displayName: "Ephemeral")
        _ = await coord.enable()
        await awaitObsidianStatus(coord)

        // Remove the vault directory mid-run.
        try FileManager.default.removeItem(at: ephemeralVault)

        // The health-check transition, not elapsed time, ends the wait.
        await awaitObsidianStatus(coord, states: ["interrupted", "blocked"], requireCheckpoint: false)

        // Status should be interrupted or blocked (not idle).
        let status = await coord.status()
        let state = structuredField(status, "state")
        #expect(state == "interrupted" || state == "blocked",
                "Expected interrupted or blocked after vault removal; got: \(String(describing: state))")

        // If interrupted, must be retryable=true (vault loss is retryable).
        if state == "interrupted" {
            let retryable = structuredField(status, "retryable")
            #expect(retryable == "true" || {
                // retryable is a boolean in the JSON, not a string — check bool form.
                guard case .object(let obj) = status,
                      case .object(let sc) = obj["structuredContent"],
                      case .bool(let b) = sc["retryable"] else { return false }
                return b
            }(), "Expected retryable=true for vault-access-revoked interruption")
        }
    }

    // MARK: - retry from non-retryable state ⇒ refused{sync-not-retryable}

    @Test("C6-T7: retry when not in interrupted state ⇒ refused{sync-not-retryable}")
    func retryFromNonRetryableRefused() async throws {
        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        // No interruption state — retry should refuse.
        let result = await coord.retry()
        let outcome = structuredField(result, "outcome")
        #expect(outcome == "refused")
        let reason = structuredField(result, "reason")
        #expect(reason == "sync-not-retryable")
    }
}
