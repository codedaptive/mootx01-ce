extension InvertedIndexStore {
    var rebuildScheduler: (any BM25RebuildScheduling)? {
        rebuildSchedulers.lazy.compactMap(\.value).first
    }

    var buildsOnQuery: Bool { !coldBuildDone || rebuildScheduler == nil }

    func setRebuildScheduler(_ scheduler: any BM25RebuildScheduling) {
        rebuildSchedulers.removeAll { $0.value == nil }
        rebuildSchedulers.append(WeakRebuildScheduler(value: scheduler))
        if dropPending || resident?.passesRebuildBound == true { rebuildScheduler?.scheduleRebuild() }
    }

    func detachRebuildScheduler(_ scheduler: any BM25RebuildScheduling) {
        rebuildSchedulers.removeAll { $0.value == nil || $0.value === scheduler }
    }

    func dropResident(refused: Bool) {
        resident = nil
        residentMemoryLedger.release(owner: ledgerOwner, key: Self.ledgerKey)
        guard residency != .nonResident(.diskBacked) else { return }
        dropPending = true
        if refused || residency == .nonResident(.ledgerRefusal) {
            residency = .nonResident(.ledgerRefusal)
        } else {
            residency = .nonResident(.dropAwaitingRebuild)
        }
        rebuildScheduler?.scheduleRebuild()
    }
}
