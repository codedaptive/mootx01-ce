extension RawMCPBackend {
    /// Maximum reply bytes before LF, including any CR; an exactly-at-cap reply is allowed.
    static let backendReplyMaxBytes = 16 * 1024 * 1024

    /// A fully discarded oversized reply. Other transport failures remain session-ending.
    struct ReplyTooLarge: Error, Sendable, CustomStringConvertible {
        let backendName: String

        var description: String { "backend \(backendName) reply exceeds 16 MiB" }
    }
}
