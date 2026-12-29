func dutyPassCalmUnits(kind: DutyKind, unitsPaid: Int, advanced: Bool) -> Int {
    kind == .factsBackfill && advanced ? max(unitsPaid, 1) : unitsPaid
}
