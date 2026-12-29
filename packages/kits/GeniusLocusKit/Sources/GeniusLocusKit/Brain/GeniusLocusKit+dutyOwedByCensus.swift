extension GeniusLocusKit {
    /// Whether the census says `kind` may be owed, without counting: its prerequisite is
    /// present and either no clean count is held or the held count is above zero. Never for
    /// span-encode while its lane is off, for the wing lexicon while its held payable is zero,
    /// or for a retrain after this open's last retrain degraded.
    func dutyOwedByCensus(_ kind: DutyKind, in handle: EstateHandle) async throws -> Bool {
        guard try await dutyPrerequisiteMet(kind, in: handle) else { return false }
        if kind == .spanEncode, await spanEncodeLaneOffReason(for: handle) != nil { return false }
        if kind == .retrainBasis, lastReindexCompleted[handle] == false { return false }
        if kind == .rootRebuild {
            return (try? await rootRebuildMetaPending(estate(for: handle))) == true
        }
        guard let census = dutyCensusByHandle[handle], !census.dirty.contains(kind),
              let held = census.counts[kind] else { return true }
        if kind == .wingLexicon { return held - census.heldWingLexiconRefusals(budget: wingLexiconBudget) > 0 }
        return held > 0
    }
}
