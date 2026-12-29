extension SignalReadError: CustomStringConvertible {
    /// The reason text for this error, identical to the Rust port's `Display` text.
    public var description: String {
        switch self {
        case .invalidMode(let mode): "invalid signal mode: \(mode)"
        case .invalidLimit(let limit): "invalid signal limit: \(limit)"
        case .invalidBudget(let budget): "invalid signal budget: \(budget)"
        case .emptyQuery: "empty signal query"
        case .unsupportedFilter: "unsupported signal filter"
        }
    }
}
