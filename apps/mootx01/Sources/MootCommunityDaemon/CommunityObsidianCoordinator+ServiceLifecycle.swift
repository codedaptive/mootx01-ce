// CommunityObsidianCoordinator+ServiceLifecycle.swift
// Starting and stopping VaultResidentService and the periodic vault health check.

import Foundation
import GeniusLocusKit
import LocusKit
import VaultKit

extension CommunityObsidianCoordinator {

    // MARK: - Service lifecycle helpers

    /// Start VaultResidentService and update runtime phase.
    ///
    /// Sets runtimePhase to .starting before starting, then .running after.
    /// Starts the health-check task. Updates checkpoint after startup resync.
    func startService(vaultURL: URL) async throws {
        // Stop any existing service cleanly before creating a new one.
        await stopService()

        runtimePhase = .starting
        let svc = VaultResidentService(
            kit: kit,
            handle: handle,
            vaultURL: vaultURL,
            pollIntervalSeconds: watcherPollSeconds,
            estatePollSeconds: estatePollSeconds,
            now: { Date() }
        )
        // start() performs the startup resync (estate→vault export + full vault→estate import).
        // Throws VaultResidentError.vaultNotFound if vault directory is gone at start time.
        try await svc.start()
        service = svc
        runtimePhase = .running

        // After startup resync, record the checkpoint. Count .md files in vault
        // as the record count (approximate: each exportable drawer → one .md file).
        updateCheckpoint(vaultURL: vaultURL)

        startHealthCheck(vaultURL: vaultURL)
    }

    /// Stop VaultResidentService and cancel the health-check task.
    func stopService() async {
        healthTask?.cancel()
        healthTask = nil
        if let svc = service {
            await svc.stop()
            service = nil
        }
        if case .running = runtimePhase { runtimePhase = .stopped }
        else if case .starting = runtimePhase { runtimePhase = .stopped }
    }

    /// Start the background health-check task.
    ///
    /// The task periodically checks vault directory accessibility. If the vault
    /// becomes inaccessible mid-run, the service is stopped and the coordinator
    /// transitions to interrupted{vault-access-revoked, retryable:true}.
    private func startHealthCheck(vaultURL: URL) {
        let intervalNs = UInt64(healthCheckSeconds) * 1_000_000_000
        healthTask = Task { [weak self] in
            while !Task.isCancelled {
                do { try await Task.sleep(nanoseconds: intervalNs) } catch { break }
                guard let self else { break }
                let accessible = await self.isVaultAccessible(vaultURL: vaultURL)
                if !accessible {
                    await self.handleVaultLoss(vaultURL: vaultURL)
                    break
                }
            }
        }
    }

    /// Check whether the vault directory is accessible.
    private func isVaultAccessible(vaultURL: URL) -> Bool {
        var isDir: ObjCBool = false
        return FileManager.default.fileExists(atPath: vaultURL.path, isDirectory: &isDir)
            && isDir.boolValue
    }
}
