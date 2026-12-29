// VectorStore+CommitObservation.swift
// Receiving committed table changes and scheduling the commit worker.

import Foundation
import PersistenceKit

extension VectorStore {

    func _rememberCommitPosition(_ key: UUID, values: [String: TypedValue]) {
        guard let address = Self._vectorPosition(of: values) else { return }
        commitPositions[key] = address
    }

    func _queueCommittedChange(_ change: TableChange) {
        committedChangeTap?(change)
        if let key = change.rowKey, let values = change.values {
            _rememberCommitPosition(key, values: values)
        }
        // Account delivery, not snapshot installation: replacements may no longer
        // survive in the table, and a delayed event can arrive after the flip.
        if change.event != .delete, let values = change.values,
           case let .text(model)? = values["model_id"], case let .uuid(id)? = values["id"],
           let bytes = pendingShadowPayloadBytes[model]?.removeValue(forKey: id) {
            shadowPayloadBytes[model, default: 0] += bytes
        }
        if _consumeMirroredChange(change) {
            completedLocalChanges.append(change)
            _completeLocalNotifications()
            return
        }
        if localWritesInFlight > 0 {
            parkedLocalReceipts.append(change)
            return
        }
        _installOrQueueCommittedChange(change)
    }

    func _installOrQueueCommittedChange(_ change: TableChange) {
        if _notificationAlreadyInstalled(change) {
            notificationInstallProbe?([change])
            return
        }
        committedChanges.append(change)
        residentRevision.bump()
        _scheduleCommitWorker()
    }

    func _scheduleCommitWorker() {
        guard shadowAdmission?.isExclusive != true,
              commitWorker == nil, !publicationTurnHeld, !deferredIndexActive,
              localWritesInFlight == 0, !committedChanges.isEmpty || !notifiedFloatPositions.isEmpty else { return }
        commitWorker = Task { [weak self] in
            await self?._installCommittedChanges()
        }
    }
}
