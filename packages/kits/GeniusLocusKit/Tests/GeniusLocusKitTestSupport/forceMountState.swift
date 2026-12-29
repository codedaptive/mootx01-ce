import GeniusLocusKit

public extension GeniusLocusKit {
    /// Test seam: sets the mount state of a registered estate. `drain` passes through
    /// `.draining` with no suspension, so a test calling `drain` never observes that state.
    func forceMountState(_ state: EstateMountState, for handle: EstateHandle) {
        mountStates[handle] = state
    }
}
