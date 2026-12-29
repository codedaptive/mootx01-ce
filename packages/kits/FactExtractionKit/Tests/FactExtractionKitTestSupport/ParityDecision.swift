public enum ParityDecision: Equatable, Sendable {
    case within, overBar, reported

    public static func of(withinBar: Bool?, gap: Double, bar: Double) -> ParityDecision {
        if withinBar == false { return .reported }
        return gap <= bar ? .within : .overBar
    }
}
