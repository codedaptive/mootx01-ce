extension ComposedRecallError: CustomStringConvertible {
    /// The Rust `Display` twin names the score column by its wire spelling.
    public var description: String {
        switch self {
        case .absentColumn(let signal):
            "threshold names the score column `\(signal.rawValue)`, which a unit does not carry"
        case .timeWindowWithoutAsOf:
            "a time-window threshold needs an as_of"
        }
    }
}
