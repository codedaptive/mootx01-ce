import PersistenceKit

extension VectorStore {

    func _drainParkedReceipts() {
        guard !parkedLocalReceipts.isEmpty else { return }
        let parked = parkedLocalReceipts
        parkedLocalReceipts = []
        for change in parked {
            if _consumeMirroredChange(change) {
                completedLocalChanges.append(change)
            } else {
                _installOrQueueCommittedChange(change)
            }
        }
        _completeLocalNotifications()
    }
}
