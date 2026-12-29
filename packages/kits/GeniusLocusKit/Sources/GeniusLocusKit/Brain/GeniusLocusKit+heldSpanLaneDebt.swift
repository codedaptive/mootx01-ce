import LocusKit

extension GeniusLocusKit {
    func heldSpanLaneDebt(in handle: EstateHandle, estate: LocusKit.Estate, laneOff: Bool) async throws -> SpanLaneDebt {
        if laneOff, let held = dutyCensusByHandle[handle]?.spanLaneDebt { return held }
        let openGeneration = derivedRebuildGenerations[handle]
        let debt = SpanLaneDebt(drawers: try await estate.countSpanIndexDebt(),
                                facts: try await estate.countFactVectorDebt())
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        dutyCensusByHandle[handle, default: DutyCensus()].spanLaneDebt = debt
        return debt
    }
}
