// CommunityEstateLifecycleCoordinator+MigrateRecoverCancel.swift
// The estate_migrate, estate_recover and estate_cancel endpoints (CORE-03).

import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.EstateLifecycle")

extension CommunityEstateLifecycleCoordinator {

    // MARK: - Endpoint: migrate

    /// Refuse the estate migration for the supplied plan.
    ///
    /// Community edition has no legacy migration source — `DefaultEstateMigrator`
    /// requires `ProviderLockProof`, `FileMigrationAuthority`, and
    /// `MigrationReceiptPersisting` infrastructure that is not wired for
    /// community builds. Rather than fabricating phantom in-progress state,
    /// this endpoint refuses honestly when no migration source is available.
    ///
    /// Returns `blocked{reason: "migration-interrupted"}` and persists
    /// NOTHING — inspect() will not surface a phantom `migrating` state after
    /// this call returns, because no operation-state.json is written here.
    ///
    /// "migration-interrupted" is the contract reason code (§reasonCodes) for a
    /// migration that cannot proceed, including when the source is unavailable.
    ///
    /// If a real migrator is later wired, this method should be replaced with
    /// a call to `DefaultEstateMigrator.migrate(planID:)`. The contract test
    /// accepts both `blocked` and `migrating` (with valid progress) as valid
    /// migrate responses.
    public func migrate(planID: UUID) async -> JSONValue {
        // Refuse without persisting anything: persisted in-progress state would make
        // inspect() report a phantom migration indefinitely. "migration-source-unavailable"
        // is not a contract reasonCodes value, hence "migration-interrupted".
        log.debug("migrate: refused planID=\(planID, privacy: .public) — migration-interrupted (source unavailable)")
        return LifecycleMCPResponse.wrap(
            LifecycleStateBuilder.blocked(reason: "migration-interrupted")
        )
    }

    // MARK: - Endpoint: recover

    /// Attempt estate recovery using a recovery choice.
    ///
    /// Community edition has no authority escalation mechanism. All recovery
    /// choices — destructive (delete, restore) and non-destructive (supply-key)
    /// alike — are refused with `blocked{reason: "authority-insufficient"}`.
    ///
    /// Every choice is refused, so `choiceID` is only logged.
    public func recover(choiceID: String) async -> JSONValue {
        // This edition has no key-supply or restore flow, so every choice is refused.
        log.debug("recover: choiceID=\(choiceID, privacy: .public) refused (authority-insufficient)")
        return LifecycleMCPResponse.wrap(LifecycleStateBuilder.blocked(reason: "authority-insufficient"))
    }

    // MARK: - Endpoint: cancel

    /// Cancel the current lifecycle operation.
    ///
    /// Marks the operation state as `.cancelled` and persists the update.
    /// `resumable` is derived truthfully: a migration interrupted before
    /// committing is resumable; a completed or unknown operation is not.
    ///
    /// Returns `blocked{reason: "operation-cancelled"}` if no active operation
    /// is found for `operationID`.
    public func cancel(operationID: UUID) async -> JSONValue {
        guard var opState = readOperationState(),
              opState.operationID == operationID.uuidString.lowercased() else {
            // No matching active operation.
            return LifecycleMCPResponse.wrap(LifecycleStateBuilder.blocked(reason: "operation-cancelled"))
        }

        // A migrating operation can be resumed after cancellation (the plan and
        // source estate are unchanged). Persist the cancelled state so a
        // subsequent inspect can report it.
        let wasResumable = opState.resumable && opState.kind == .migrating
        opState.kind = .cancelled
        opState.resumable = wasResumable
        writeOperationState(opState)
        log.debug("cancel: operationID=\(operationID, privacy: .public) resumable=\(wasResumable, privacy: .public)")
        return LifecycleMCPResponse.wrap(LifecycleStateBuilder.cancelled(resumable: wasResumable))
    }
}
