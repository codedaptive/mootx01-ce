// CommunityObsidianCoordinator+Interruption.swift
// Vault loss, interruption and renewal marking, and the sync checkpoint.
// CHECKPOINT DURABILITY
// ───────────────────────────────────────────────────────────────────────────
// checkpointAt and recordCount are persisted to obsidian-state.json after every
// successful startup resync. A new coordinator instance (fresh daemon restart)
// reads these from disk — the checkpoint survives restarts. The service performs
// a full bidirectional resync on start(), which is idempotent due to the
// drawersSkippedUnchanged dedup in VaultBridge. Content that was already synced
// before the restart is not duplicated.

import Foundation
import MootProductIdentity
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Obsidian")

extension CommunityObsidianCoordinator {

    /// Handle vault loss (directory removed or access revoked mid-run).
    ///
    /// Stops the service, transitions to interrupted state, and persists the
    /// error so status() and retry() reflect it accurately.
    func handleVaultLoss(vaultURL: URL) async {
        log.warning("obsidian: vault became inaccessible — transitioning to interrupted: \(vaultURL.path, privacy: .public)")
        await stopService()
        markInterrupted(reason: "vault-access-revoked", retryable: true)
        // Also mark the authorization as needing renewal so obsidian_authorization
        // returns needsRenewal instead of valid (the vault URL can't be reached).
        if let auth = readAuthorization() {
            markAuthNeedsRenewal(auth: auth, reason: "vault-access-revoked")
        }
    }

    /// Persist an interrupted state.
    func markInterrupted(reason: String, retryable: Bool) {
        runtimePhase = .interrupted(reason: reason, retryable: retryable)
        var state = readState()
        state.interruptedReason = reason
        state.interruptedRetryable = retryable
        writeState(state)
    }

    /// Persist authorization-needs-renewal state.
    func markAuthNeedsRenewal(auth: PersistedAuthorization, reason: String) {
        var updated = auth
        updated.needsRenewal = true
        updated.renewalReason = reason
        writeAuthorization(updated)
    }

    /// Update the checkpoint after a successful sync.
    ///
    /// checkpointAt = current time.
    /// recordCount = number of .md files currently in the vault directory.
    func updateCheckpoint(vaultURL: URL) {
        var state = readState()
        state.checkpointAt = iso8601Encode(Date())
        state.recordCount = countVaultMdFiles(vaultURL: vaultURL)
        writeState(state)
    }

    /// Count the number of .md files in the vault directory tree.
    ///
    /// Used as an approximation of record count (each exportable drawer →
    /// one .md note). Hidden files and non-.md files are excluded, matching
    /// VaultWatcher's enumeration policy.
    private func countVaultMdFiles(vaultURL: URL) -> Int {
        guard let enumerator = FileManager.default.enumerator(
            at: vaultURL,
            includingPropertiesForKeys: [],
            options: [.skipsHiddenFiles]
        ) else { return 0 }
        var count = 0
        for case let url as URL in enumerator where url.pathExtension == "md" {
            count += 1
        }
        return count
    }
}
