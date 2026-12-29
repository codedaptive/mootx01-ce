import Foundation

public extension GeniusLocusKit {
    /// What `kind` owes on `handle` and how much of it a batch can pay now: nothing while the
    /// span-encode lane is off (with its reason), the wing lexicon less its held refusals.
    func dutyDebtStatus(_ kind: DutyKind, in handle: EstateHandle, now: Date) async throws -> DutyDebtStatus {
        let owed = try await dutyDebt(kind, in: handle, now: now)
        switch kind {
        case .spanEncode:
            guard let reason = await spanEncodeLaneOffReason(for: handle) else { break }
            return DutyDebtStatus(owed: owed, payable: 0, stopReason: reason)
        case .wingLexicon:
            let held = dutyCensusByHandle[handle]?.heldWingLexiconRefusals(budget: wingLexiconBudget) ?? 0
            return DutyDebtStatus(owed: owed, payable: max(0, owed - held), stopReason: nil)
        default:
            break
        }
        return DutyDebtStatus(owed: owed, payable: owed, stopReason: nil)
    }
}
