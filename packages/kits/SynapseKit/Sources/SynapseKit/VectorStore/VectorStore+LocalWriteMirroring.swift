// VectorStore+LocalWriteMirroring.swift
// Matching notifications against locally mirrored writes.

import PersistenceKit

extension VectorStore {

    /// A snapshot can precede most of its batch's notifications. Remember its
    /// binary membership so those deliveries do not each rebuild the estate.
    /// Locally observed writes invalidate this shortcut; in-flight recovery
    /// always queues even an apparently redundant notification (S-280).
    /// The shortcut requires installedSnapshotRevision to match residentRevision.
    /// Recovery establishes that match after _installGenerationSelection loads
    /// every registry row; begin and publish in this store bump residentRevision.
    /// Thus a missing cache key has no registry row and serves generation 0.
    func _notificationAlreadyInstalled(_ change: TableChange) -> Bool {
        guard !publicationTurnHeld, localWritesInFlight == 0, !publicationOwed,
              installedSnapshotRevision == residentRevision.value, let key = change.rowKey else { return false }
        if change.event == .delete {
            if let address = commitPositions[key],
               address.generation != (servingGenerations[address.position.modelID] ?? 0) { return true }
            guard installedBinaryRows[key] == nil else { return false }
            if let address = commitPositions[key] {
                floatIndices.removeValue(forKey: address.position.modelID)
                _invalidateHNSWLane(for: address.position.modelID)
            } else {
                floatIndices.removeAll()
                _invalidateAllHNSWLanes()
            }
            residentRevision.bump()
            installedSnapshotRevision = residentRevision.value
            return true
        }
        guard let values = change.values, case let .text(model)? = values["model_id"],
              case let .int(generation)? = values["generation"] else { return false }
        if generation != (servingGenerations[model] ?? 0) { return true }
        if installedBinaryRows[key] == MirroredVectorChange(key: key, values: values) { return true }
        return _notificationLeavesBinaryUnchanged(values)
    }

    /// A serving non-binary row at a position with no installed binary row
    /// leaves the binary lane as installed. A float32 row is pended for the
    /// commit worker, which applies the committed row at its position (SPEC
    /// B-3f, B-13h); its membership bump runs here, at receipt, so a rebuild,
    /// load or exact build that read the table before the commit abandons its
    /// install. Any other kind drops the model's float lane (change of kind).
    private func _notificationLeavesBinaryUnchanged(_ values: [String: TypedValue]) -> Bool {
        guard case let .int(kind)? = values["kind"], kind != Int64(VectorKind.binary.rawValue),
              let address = Self._vectorPosition(of: values),
              !installedBinaryPositions.contains(address.position) else { return false }
        let model = address.position.modelID
        if kind == Int64(VectorKind.float32.rawValue) {
            _bumpHNSWMembership(for: model)
            notifiedFloatPositions.append(address.position)
            _scheduleCommitWorker()
        } else {
            floatIndices.removeValue(forKey: model)
            _invalidateHNSWLane(for: model)
        }
        residentRevision.bump()
        installedSnapshotRevision = residentRevision.value
        return true
    }

    func _completeLocalNotifications() {
        guard localWritesInFlight == 0, !deferredIndexActive, !publicationOwed,
              !completedLocalChanges.isEmpty else { return }
        notificationInstallProbe?(completedLocalChanges)
        completedLocalChanges = []
    }

    /// Credits cover ordinary writes whose existing amortised mirror already
    /// installed the change, and item and exact-key deletes whose resident removal
    /// follows their commit. Caller-transaction staging never receives a credit.
    func _discardLocallyMirroredChanges() {
        guard localWritesInFlight == 0, !publicationTurnHeld else { return }
        var remaining: [TableChange] = []
        var installed: [TableChange] = []
        for change in committedChanges {
            if _consumeMirroredChange(change) {
                installed.append(change)
            } else {
                remaining.append(change)
            }
        }
        committedChanges = remaining
        completedLocalChanges.append(contentsOf: installed)
        _completeLocalNotifications()
    }

    func _consumeMirroredChange(_ change: TableChange) -> Bool {
        guard let key = change.rowKey else { return false }
        if change.event == .delete { return _consumeDeleteCredit(key) }
        guard let values = change.values else { return false }
        let signature = MirroredVectorChange(key: key, values: values)
        guard let count = locallyMirroredChanges[signature], count > 0 else { return false }
        locallyMirroredChanges[signature] = count == 1 ? nil : count - 1
        return true
    }

    func _finishLocalWrite(mirrored: Bool) {
        localWritesInFlight -= 1
        if !mirrored { _markPublicationOwed() }
        _drainParkedReceipts()
        if mirrored {
            _discardLocallyMirroredChanges()
        } else {
            locallyMirroredChanges = [:]
        }
        _scheduleCommitWorker()
    }
}
