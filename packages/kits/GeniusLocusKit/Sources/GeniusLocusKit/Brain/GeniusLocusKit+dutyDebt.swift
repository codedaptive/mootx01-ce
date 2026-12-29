
import Foundation
import LocusKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Fold the audit events written since the last census into the dirty
    /// set and advance the cursor. Throws `estateNotOpen` for a handle not in
    /// the registry before it creates any census, and throws it, writing
    /// nothing, when a close, or a close and reopen, lands during its awaits:
    /// the census it folded belongs to that open.
    func foldDutyCensus(in handle: EstateHandle, now: Date) async throws {
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        let estate = try estate(for: handle)
        var census = dutyCensusByHandle[handle] ?? DutyCensus()
        guard let start = census.cursor else {
            // First census of this open: everything is dirty already; the
            // cursor is the last instant of the previous millisecond. `now`
            // narrows by the same rule the audit writers stamp with
            // (EpochMillis.from), so the cursor and their stamps agree.
            let nowMillis = EpochMillis.from(now)
            census.cursor = HLC(physicalTime: nowMillis - 1, logicalCount: Int32.max, nodeID: Int32.max)
            dutyCensusByHandle[handle] = census
            return
        }
        var after = start
        var folds = 0
        var centroidSourceChanged = false
        while folds < DutyCensus.maxFolds {
            let events = try await estate.auditEvents(after: after, limit: DutyCensus.auditFold)
            guard let last = events.last else { break }
            for event in events {
                let touched = DutyCensus.dutiesTouched(by: event.verb)
                // A capture adds a drawer with no vectors yet: its sources
                // reach the container centroids through a keyed fold when it
                // is encoded, so it owes no rebuild. Every other structural
                // write may change a source the lanes already hold.
                if touched.contains(.spanEncode), event.verb != DutyCensus.captureVerb { centroidSourceChanged = true }
                if !census.dirty.isSuperset(of: DutyKind.allCases) {
                    census.dirty.formUnion(touched)
                }
            }
            after = last.hlc
            folds += 1
            if events.count < DutyCensus.auditFold { break }
        }
        if folds == DutyCensus.maxFolds {
            // More may remain: count everything again next time rather than
            // trust a partial fold.
            census.dirty = Set(DutyKind.allCases)
        }
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        if centroidSourceChanged, vectorStores[handle] != nil {
            try await markContainerCentroidsDirty(handle, now: now)
            guard isStillOpen(handle, since: openGeneration) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
        }
        census.cursor = after
        dutyCensusByHandle[handle] = census
    }

    func dutyDebt(_ kind: DutyKind, in handle: EstateHandle, now: Date) async throws -> Int {
        _ = try estate(for: handle)
        let openGeneration = derivedRebuildGenerations[handle]
        guard try await dutyPrerequisiteMet(kind, in: handle) else {
            guard isStillOpen(handle, since: openGeneration) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            recordDutyReading(kind, count: 0, in: handle, now: now)
            return 0
        }
        if kind == .factsBackfill { return factsBackfillDebt(handle) }
        if foregroundGate.isBusy { return dutyCensusHeld(kind, in: handle) }
        if kind == .spanEncode, await spanEncodeLaneOffReason(for: handle) != nil {
            return try await heldSpanEncodeDebt(in: handle, now: now, since: openGeneration)
        }
        try await foldDutyCensus(in: handle, now: now)
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        if kind != .rootRebuild, let census = dutyCensusByHandle[handle], !census.dirty.contains(kind),
           let count = census.counts[kind] {
            recordDutyReading(kind, count: count, in: handle, now: now)
            return count
        }
        return try await takeDutyCount(kind, in: handle, now: now, since: openGeneration)
    }

    /// Keep `count` as the census's latest answer for `kind` on `handle`;
    /// nothing for a handle not in the registry.
    func recordDutyReading(_ kind: DutyKind, count: Int, in handle: EstateHandle, now: Date) {
        guard registry[handle] != nil else { return }
        dutyCensusByHandle[handle, default: DutyCensus()].readings[kind] = DutyCensusReading(count: count, at: now)
    }

    func dutyPrerequisiteMet(_ kind: DutyKind, in handle: EstateHandle) async throws -> Bool {
        switch kind {
        case .spanEncode:
            let provisioned = (try? await provisionedEmbeddingProvider(for: handle)) == Self.encoderProviderID
            return provisioned && vectorStores[handle] != nil
        case .subjectBackfill:
            return subjectProducers[handle] != nil
        case .factExtraction:
            return factExtractors[handle] != nil
        case .wingLexicon, .roomTopics, .retrainBasis:
            return corpusKits[handle] != nil
        case .latticeScore:
            return latticeScorers[handle] != nil
        case .rootRebuild:
            return roomRollupsLanded[handle] != nil
        case .anomalySweep, .chestRebin, .factsBackfill:
            return true
        }
    }
}
