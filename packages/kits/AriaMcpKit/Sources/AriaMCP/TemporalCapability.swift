import AriaMCPWire
import Foundation

// MARK: - Temporal Capability (structured capabilities object)

/// Structured representation of the temporal recall capability signal,
/// mirroring the `temporal:` control line for `capabilities.temporal` in
/// structuredContent. Absent when no temporal narration applies or when
/// the narration is the loose date-seeking variant (which has no
/// mode/source/grab/from/to structure).
public struct TemporalCapability: Sendable, Equatable {
    public let mode: String
    public let source: String
    public let grab: String
    public let from: String
    public let to: String
    /// Widened days when the window was broadened; absent if not widened.
    public let widenedDays: Int?

    public init(mode: String, source: String, grab: String,
                from: String, to: String, widenedDays: Int? = nil) {
        self.mode = mode
        self.source = source
        self.grab = grab
        self.from = from
        self.to = to
        self.widenedDays = widenedDays
    }
}
