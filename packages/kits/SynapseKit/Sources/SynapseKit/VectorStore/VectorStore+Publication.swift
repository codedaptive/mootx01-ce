// VectorStore+Publication.swift
// The publication turn and its owed, served and failed state.

import PersistenceKit

extension VectorStore {

    func _acquirePublicationTurn() async {
        guard publicationTurnHeld else {
            publicationTurnHeld = true
            return
        }
        await withCheckedContinuation { publicationWaiters.append($0) }
    }

    func _releasePublicationTurn() {
        if publicationWaiters.isEmpty {
            publicationTurnHeld = false
            // Receipt cannot schedule while the turn is held; drain queued events
            // even when no later publish or local write will wake the worker.
            _scheduleCommitWorker()
        } else {
            publicationWaiters.removeFirst().resume()
        }
    }

    func _markPublicationOwed(for models: Set<String>? = nil) {
        if !publicationOwed {
            publicationFloatModels = models
        } else if let models {
            publicationFloatModels?.formUnion(models)
        } else {
            publicationFloatModels = nil
        }
        publicationOwed = true
    }

    /// The serving-generation changes among `changes`: the models with a
    /// delete, and the positions an insert or update wrote. nil denotes an
    /// event without enough identity to limit invalidation. Generation
    /// selection comes from the same committed read as the vectors.
    func _servingChanges(
        by changes: ArraySlice<TableChange>, generations: GenerationStamp
    ) -> (deleted: Set<String>, written: Set<VKLogicalPos>)? {
        var deleted: Set<String> = []
        var written: Set<VKLogicalPos> = []
        for change in changes {
            if change.event == .delete {
                guard let key = change.rowKey, let address = commitPositions[key] else { return nil }
                if address.generation == (generations[address.position.modelID] ?? 0) {
                    deleted.insert(address.position.modelID)
                }
                continue
            }
            guard let address = change.values.flatMap(Self._vectorPosition(of:)) else { return nil }
            if address.generation == (generations[address.position.modelID] ?? 0) { written.insert(address.position) }
        }
        return (deleted, written)
    }

    /// Drop the models a queued serving delete names, owed models, and lanes
    /// stale against the committed snapshot (SPEC B-13h scoped invalidation).
    /// A model whose queued changes only wrote rows keeps its lanes: recovery
    /// applies their committed rows. Unknown change or debt scope still drops
    /// every lane.
    func _invalidateRecoveredFloatLanes(_ deletedModels: Set<String>?, generations: GenerationStamp) {
        guard let deletedModels, !publicationOwed || publicationFloatModels != nil else {
            floatIndices.removeAll()
            _invalidateAllHNSWLanes()
            return
        }
        let staleExact = floatIndices.keys.filter { floatIndexGenerations[$0] != (generations[$0] ?? 0) }
        let staleHNSW = hnswIndices.keys.filter { hnswLaneGenerations[$0] != (generations[$0] ?? 0) }
        for model in deletedModels.union(publicationOwed ? (publicationFloatModels ?? []) : [])
            .union(staleExact).union(staleHNSW) {
            floatIndices.removeValue(forKey: model)
            _invalidateHNSWLane(for: model)
        }
    }

    func _acknowledgeCommittedChanges(through count: Int) {
        let installed = Array(committedChanges.prefix(count)) + completedLocalChanges
        completedLocalChanges = []
        committedChanges.removeFirst(count)
        for change in installed { _ = _consumeMirroredChange(change) }
        notificationInstallProbe?(installed)
    }

    func _retainPublicationFailure(_ error: any Error) -> SynapseKitError {
        let failure = (error as? SynapseKitError)
            ?? .storeUnavailable("resident publication failed: \(error)")
        _markPublicationOwed()
        publicationError = failure
        return failure
    }
}
