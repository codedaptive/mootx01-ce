// VectorStore+CommitTestingSeams.swift
// Test seams over the commit worker and publication turn.

import PersistenceKit

extension VectorStore {

    /// Hold the commit worker before it attempts ordinary admission.
    func _setCommitWorkerEntryHoldForTesting(_ hold: (@Sendable () async -> Void)?) {
        commitWorkerEntryHold = hold
    }

    /// Hold recovery after each candidate is built, before it is adopted.
    func _setRecoveryCandidateAdoptionHoldForTesting(_ hold: (@Sendable () async -> Void)?) {
        recoveryCandidateAdoptionHold = hold
    }

    /// Observe the commit worker's admission result synchronously after its attempt.
    func _setCommitWorkerAdmissionProbeForTesting(_ probe: (@Sendable (Bool) -> Void)?) {
        commitWorkerAdmissionProbe = probe
    }

    /// Observe each committed change before queue processing or deduplication.
    func _setCommittedChangeTapForTesting(_ tap: (@Sendable (TableChange) -> Void)?) {
        committedChangeTap = tap
    }

    /// Redeliver a committed change through the queue and request worker scheduling.
    func _redeliverCommittedChangeForTesting(_ change: TableChange) {
        _queueCommittedChange(change)
        _scheduleCommitWorker()
    }

    /// Return the recorded publication failure's description, or nil when none is recorded.
    func _publicationFailureForTesting() -> String? {
        publicationError.map { String(describing: $0) }
    }

    func _setResidentNotificationInstallProbe(_ probe: @escaping @Sendable ([TableChange]) -> Void) {
        notificationInstallProbe = probe
    }

    func _residentNotificationWorkForTesting() -> (queued: Int, scheduled: Bool) {
        (committedChanges.count, commitWorker != nil)
    }

    /// Whether the publication turn is held and how many callers wait for it.
    /// Internal test probe: a test polls it to see a caller parked on the turn
    /// rather than waiting on a timer.
    func _publicationTurnStateForTesting() -> (held: Bool, waiters: Int) {
        (publicationTurnHeld, publicationWaiters.count)
    }
}
