extension KeywordIndexResidency {
    public enum Reason: Sendable, Equatable {
        case ledgerRefusal
        case diskBacked
        case dropAwaitingRebuild
    }
}
