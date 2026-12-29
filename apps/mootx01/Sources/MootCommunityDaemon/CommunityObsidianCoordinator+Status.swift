// CommunityObsidianCoordinator+Status.swift
// Resuming the Obsidian service after a restart, and the moot_community_obsidian_status endpoint.

import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Obsidian")

extension CommunityObsidianCoordinator {

    // MARK: - Resume after restart

    /// Resume the service if the persisted state says enabled=true.
    ///
    /// Call this once from the composition root after constructing the coordinator.
    /// A new coordinator starts in .stopped phase regardless of the persisted flag;
    /// this method re-starts the service if appropriate.
    ///
    /// In tests, call this to simulate what the daemon does on startup.
    public func resumeIfEnabled() async {
        let state = readState()
        guard state.enabled else { return }
        // Guard: authorization must be present and valid.
        guard let auth = readAuthorization(), auth.estateID == handle.estateUUID,
              !auth.needsRenewal else { return }
        guard let vaultURL = URL(string: auth.vaultURL) else { return }
        do {
            try await startService(vaultURL: vaultURL)
            log.info("obsidian: resumed service after daemon restart (vault: \(auth.displayName, privacy: .public))")
        } catch {
            log.error("obsidian: resume failed: \(error, privacy: .public)")
            markInterrupted(reason: "vault-access-revoked", retryable: true)
        }
    }

    // MARK: - Endpoint: moot_community_obsidian_status

    /// Return the current sync service status as an ObsidianStatus union.
    ///
    /// Status projection rules (in priority order):
    ///   1. No authorization file → blocked{vault-authorization-missing}.
    ///   2. Auth.needsRenewal     → interrupted{vault-access-revoked, retryable:true}
    ///      (the vault was previously authorized but access was revoked; the caller
    ///      must call obsidian_authorization to see the full renewal details).
    ///   3. Service not enabled   → paused (with truthful checkpoint if available).
    ///   4. Runtime interrupted   → interrupted{reason, retryable} (persisted).
    ///   5. Runtime starting      → starting.
    ///   6. Runtime running       → idle (with checkpoint if available).
    public func status() async -> JSONValue {
        let state = readState()
        let auth = readAuthorization().flatMap { $0.estateID == handle.estateUUID ? $0 : nil }

        // Rule 1: no vault selected → blocked.
        guard let auth else {
            return ObsidianStatus.blocked(
                reason: "vault-authorization-missing",
                checkpointAt: nil,
                recordCount: nil
            ).toJSONValue()
        }

        let checkpoint = parseISO8601(state.checkpointAt)
        let recordCount = state.recordCount

        // Rule 2: authorization needs renewal → interrupted (retryable=true).
        if auth.needsRenewal {
            return ObsidianStatus.interrupted(
                reason: "vault-access-revoked",
                retryable: true,
                checkpointAt: checkpoint,
                recordCount: recordCount
            ).toJSONValue()
        }

        // Rule 3: not enabled → paused.
        guard state.enabled else {
            return ObsidianStatus.paused(
                checkpointAt: checkpoint,
                recordCount: recordCount
            ).toJSONValue()
        }

        // Rule 4: persisted interruption (set by health-check task or start failure).
        if let reason = state.interruptedReason, let retryable = state.interruptedRetryable {
            return ObsidianStatus.interrupted(
                reason: reason,
                retryable: retryable,
                checkpointAt: checkpoint,
                recordCount: recordCount
            ).toJSONValue()
        }

        // Rule 5: runtime starting.
        if case .starting = runtimePhase {
            return ObsidianStatus.starting.toJSONValue()
        }

        // Rule 6: runtime interrupted (detected by health-check but not yet persisted —
        // this handles the in-flight case where health-check fired but state write is pending).
        if case let .interrupted(reason, retryable) = runtimePhase {
            return ObsidianStatus.interrupted(
                reason: reason,
                retryable: retryable,
                checkpointAt: checkpoint,
                recordCount: recordCount
            ).toJSONValue()
        }

        // Default: service is enabled and running — idle.
        return ObsidianStatus.idle(
            checkpointAt: checkpoint,
            recordCount: recordCount
        ).toJSONValue()
    }
}
