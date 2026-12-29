extension RuntimeFailure {
    static func classed(_ error: any Error) -> RuntimeFailure? {
        switch error {
        case let failure as RuntimeFailure: return failure
        case let refusal as ModelEngineRefusal: return refusal.runtimeFailure
        case let noRung as ModelComputeLadder.NoRung: return noRung.runtimeFailure
        default: return nil
        }
    }
}
