// CommunityObsidianCoordinator+DisableRetry.swift
// The moot_community_obsidian_disable and moot_community_obsidian_retry endpoints.

import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Obsidian")

extension CommunityObsidianCoordinator {

    // MARK: - Endpoint: moot_community_obsidian_disable

    /// Disable the sync service.
    ///
    /// Preserves vault content on disk (policy per disable-preserves-content fixture).
    /// Reports truthful pending and checkpoint state.
    ///
    /// Returns:
    ///   - disabledOnly: service stopped, vault content preserved.
    ///   - failed{reason}: unexpected error during stop.
    public func disable() async -> JSONValue {
        // Stop the service and health check task.
        await stopService()

        // Persist disabled state (preserve checkpointAt/recordCount honestly).
        var state = readState()
        state.enabled = false
        // Do NOT clear checkpointAt/recordCount — preserve them truthfully.
        // Do NOT clear interruptedReason — callers can see the last error.
        writeState(state)

        log.info("obsidian: service disabled (vault content preserved)")
        // disabledOnly: vault content is preserved on disk, not removed.
        return ObsidianDisableOutcome.disabledOnly.toJSONValue()
    }

    // MARK: - Endpoint: moot_community_obsidian_retry

    /// Retry after an interruption.
    ///
    /// Preconditions:
    ///   - Prior state must be interrupted AND retryable=true →
    ///     else refused{sync-not-retryable}.
    ///   - Authorization must be present and valid → else refused.
    ///
    /// On success:
    ///   - Clears interruption state.
    ///   - Restarts VaultResidentService.
    ///   - Returns restarted.
    public func retry() async -> JSONValue {
        let state = readState()

        // The retry is valid when enabled=true AND an interruptedReason exists
        // AND it is retryable. If enabled=false, a retry is nonsensical (user
        // should call enable; retry is for recovering from mid-run failures).
        guard state.enabled else {
            return ObsidianRetryOutcome.refused(reason: "sync-not-retryable").toJSONValue()
        }

        // Check persisted interrupted state first.
        if let _ = state.interruptedReason {
            guard let retryable = state.interruptedRetryable, retryable else {
                return ObsidianRetryOutcome.refused(reason: "sync-not-retryable").toJSONValue()
            }
        }

        // Check runtime interrupted phase (not yet persisted).
        if case let .interrupted(_, retryable) = runtimePhase, !retryable {
            return ObsidianRetryOutcome.refused(reason: "sync-not-retryable").toJSONValue()
        }

        // For retry to make sense, there should be an interruption to recover from.
        // If neither persisted nor runtime interrupted state exists, refuse.
        let hasInterruption: Bool = {
            if case .interrupted = runtimePhase { return true }
            return state.interruptedReason != nil
        }()
        guard hasInterruption else {
            return ObsidianRetryOutcome.refused(reason: "sync-not-retryable").toJSONValue()
        }

        guard let auth = readAuthorization(), auth.estateID == handle.estateUUID, !auth.needsRenewal,
              let vaultURL = URL(string: auth.vaultURL) else {
            return ObsidianRetryOutcome.refused(reason: "sync-not-retryable").toJSONValue()
        }

        // Clear interruption state and restart.
        var newState = readState()
        newState.interruptedReason = nil
        newState.interruptedRetryable = nil
        writeState(newState)
        runtimePhase = .stopped

        do {
            try await startService(vaultURL: vaultURL)
        } catch {
            log.error("obsidian: retry: service restart failed: \(error, privacy: .public)")
            markInterrupted(reason: "vault-access-revoked", retryable: true)
            return ObsidianRetryOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        log.info("obsidian: service restarted after retry")
        return ObsidianRetryOutcome.restarted.toJSONValue()
    }
}
