extension GeniusLocusKit {
    func dutyCensusHeld(_ kind: DutyKind, in handle: EstateHandle) -> Int {
        kind == .factsBackfill ? factsBackfillDebt(handle) : dutyCensusByHandle[handle]?.heldCount(kind) ?? 0
    }
}
