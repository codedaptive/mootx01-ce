extension GeniusLocusKit {
    func applyDutyCensusMarks(_ marks: [DutyCensusMark], _ kind: DutyKind, in handle: EstateHandle) {
        for mark in marks {
            switch mark {
            case .paid(let scope): dutyScopePaid(kind, scope: scope, in: handle)
            case .refused(let scope): dutyScopeRefused(kind, scope: scope, in: handle)
            case .held(let wingID, let hold): holdWingLexiconRefusal(wingID, hold, in: handle)
            case .unheld(let wingID): dutyCensusByHandle[handle]?.wingLexiconHolds[wingID] = nil
            case .batchRan: dutyBatchRan(kind, in: handle)
            }
        }
    }
}
