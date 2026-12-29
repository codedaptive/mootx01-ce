// CommunityObsidianCoordinator+Enable.swift
// The moot_community_obsidian_enable endpoint.

import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Obsidian")

extension CommunityObsidianCoordinator {

    // MARK: - Endpoint: moot_community_obsidian_enable

    /// Enable the sync service.
    ///
    /// Preconditions (fail-closed):
    ///   - Authorization must exist and not need renewal → refused{vault-authorization-missing}.
    ///   - The vault URL must still be accessible → refused{vault-authorization-missing}.
    ///
    /// On success:
    ///   - Starts VaultResidentService (triggers startup resync).
    ///   - Updates obsidian-state.json (enabled=true, clears interruption state).
    ///   - Returns enabled.
    public func enable() async -> JSONValue {
        guard let auth = readAuthorization(), auth.estateID == handle.estateUUID else {
            return ObsidianEnableOutcome.refused(reason: "vault-authorization-missing").toJSONValue()
        }
        guard !auth.needsRenewal else {
            return ObsidianEnableOutcome.refused(reason: "vault-authorization-missing").toJSONValue()
        }
        guard let vaultURL = URL(string: auth.vaultURL) else {
            return ObsidianEnableOutcome.refused(reason: "vault-authorization-missing").toJSONValue()
        }

        // Verify vault accessibility before starting.
        var isDir: ObjCBool = false
        guard
            FileManager.default.fileExists(atPath: vaultURL.path, isDirectory: &isDir),
            isDir.boolValue
        else {
            // Vault inaccessible — mark as needing renewal.
            markAuthNeedsRenewal(auth: auth, reason: "vault-access-revoked")
            return ObsidianEnableOutcome.refused(reason: "vault-authorization-missing").toJSONValue()
        }

        // Persist enabled state (clear any prior interruption).
        var state = readState()
        state.enabled = true
        state.interruptedReason = nil
        state.interruptedRetryable = nil
        writeState(state)

        do {
            try await startService(vaultURL: vaultURL)
        } catch {
            // Service failed to start — mark interrupted and persist.
            log.error("obsidian: enable: service start failed: \(error, privacy: .public)")
            markInterrupted(reason: "vault-access-revoked", retryable: true)
            return ObsidianEnableOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        log.info("obsidian: service enabled (vault: \(auth.displayName, privacy: .public))")
        return ObsidianEnableOutcome.enabled.toJSONValue()
    }
}
