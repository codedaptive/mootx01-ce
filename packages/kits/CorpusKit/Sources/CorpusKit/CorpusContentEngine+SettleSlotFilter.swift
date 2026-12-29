// CorpusContentEngine+SettleSlotFilter.swift
//
// Which slots a young-basis settle's re-embed skips for a record. The settle
// retrains only its own slots (`onlyModelIDs`); every other trainable slot S
// keeps its basis and serving generation. For a record current with its
// source, the re-embed skips S only when the record's coverage row for S
// names S's current basis digest: that row proves the record has an S vector
// made under the serving basis. Otherwise (no S vector, or one made under
// another basis) S is written with its serving basis into its serving
// generation, with a new coverage row. A record behind its source gets every
// slot. A skipped slot's coverage bit is set in the new checkpoint because the
// coverage row proves it, never copied from the old checkpoint. S's digest
// cannot change during the pass: the settle trains only its own slots.
// A slot whose building shadow the settle abandoned before the pass
// (`settleAbandonedModelIDs`) is never skipped and its coverage row is never used:
// a record ingested while that shadow was building has a coverage row at S's
// digest but its S vector only in the abandoned shadow.
//
// Tests: SettleYoungSlotsOnlyTests (settleWritesUnselectedSlotMissingItsVector,
// settleRewritesEverySlotForARecordBehindItsSource,
// passageSettleLeavesUnselectedUntrainedSlotAlone),
// SettleAbandonedShadowTests (settleWritesRecordsIngestedIntoAnAbandonedShadow).

extension CorpusContentEngine {
    /// The trainable slots outside `onlyModelIDs` and
    /// `settleAbandonedModelIDs` that a settle skips for `record`, keyed by model ID, and their coverage bits. Empty unless
    /// `existing` is current for `record` (live, same revision, digest and
    /// index version). `isCovered(modelID, digest)` answers whether the
    /// record's coverage row for the model names that digest.
    func settleSlotFilter(
        onlyModelIDs: Set<String>?, existing: CorpusIndexState?, record: CorpusContentRecord,
        isCovered: (String, String) -> Bool
    ) -> (skipped: Set<String>, carried: Int64) {
        guard let onlyModelIDs, let existing, !existing.isRemoved,
              existing.revision == record.revision, existing.digest == record.digest,
              existing.indexVersion == Self.indexVersion
        else { return ([], 0) }
        var skipped: Set<String> = []
        var carried: Int64 = 0
        for slot in settleGatedSlots(onlyModelIDs)
        where isCovered(slot.provider.modelID, slot.basisDigest) {
            skipped.insert(slot.provider.modelID)
            guard let k = coverageMaskBitOffset(for: slot.provider.modelID) else { continue }
            carried |= 1 << (indexCoverageMaskShift + k)
        }
        return (skipped, carried)
    }

    /// The whole-content settle's skips for one batch: `coveredBySlot` for
    /// `embedQueueRecords`' covered gate (the records each unselected slot
    /// skips) and each record's coverage bits for those slots. Reads the
    /// batch's checkpoints and, per slot `settleGatedSlots` names, its
    /// coverage at its current digest.
    func settleCoverage(
        onlyModelIDs: Set<String>, records: [CorpusContentRecord]
    ) async throws -> (coveredBySlot: [String: Set<CorpusContentID>], carried: [CorpusContentID: Int64]) {
        let known = try await indexState.states(for: records.map(\.id))
        var current: [String: Set<CorpusContentID>] = [:]
        for slot in settleGatedSlots(onlyModelIDs) {
            current[slot.provider.modelID] = try await coverageStore.coveredContentIDs(
                modelID: slot.provider.modelID, basisDigest: slot.basisDigest)
        }
        var coveredBySlot: [String: Set<CorpusContentID>] = [:]
        var carried: [CorpusContentID: Int64] = [:]
        for record in records {
            let filter = settleSlotFilter(
                onlyModelIDs: onlyModelIDs, existing: known[record.id], record: record
            ) { modelID, _ in current[modelID]?.contains(record.id) == true }
            for modelID in filter.skipped { coveredBySlot[modelID, default: []].insert(record.id) }
            carried[record.id] = filter.carried
        }
        return (coveredBySlot, carried)
    }

    /// The passage settle's skips for one record, from its coverage rows.
    /// Reads nothing unless the pass is a settle's.
    func settleSkippedSlots(
        onlyModelIDs: Set<String>?, existing: CorpusIndexState?, record: CorpusContentRecord
    ) async throws -> (skipped: Set<String>, carried: Int64) {
        guard onlyModelIDs != nil else { return ([], 0) }
        let rows = try await coverageStore.coverage(for: record.id)
        return settleSlotFilter(onlyModelIDs: onlyModelIDs, existing: existing, record: record) {
            rows[$0] == $1
        }
    }

    /// The trained, trainable slots a settle does not retrain and whose
    /// coverage it trusts: not those whose shadow it abandoned. An untrained
    /// slot has no vectors to keep and none it can write.
    private func settleGatedSlots(_ onlyModelIDs: Set<String>) -> [Slot] {
        slots.filter {
            $0.freshBasisBlob != nil && $0.basisDigest != Self.untrainedDigest
                && !onlyModelIDs.contains($0.provider.modelID)
                && !settleAbandonedModelIDs.contains($0.provider.modelID)
        }
    }
}
