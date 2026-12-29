import Foundation
import FactExtractionKit

/// The user's TypeSafe API key. Its descriptions are redacted, so neither
/// string interpolation nor a debugger's dump shows it; only the transport
/// reads `value`, for the `Authorization` header.
public struct JevKey: Sendable, Equatable, CustomStringConvertible, CustomDebugStringConvertible, CustomReflectable {
    /// The key, for the transport alone.
    public let value: String
    /// A key over `value`, trimmed; nil when it is empty or holds a character
    /// outside visible ASCII (the key goes into an HTTP header, so a space, a
    /// control character or a line break is refused). Rust twin: `JevKey::new`.
    public init?(_ value: String) {
        let trimmed = value.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, trimmed.utf8.allSatisfy({ (0x21...0x7e).contains($0) }) else { return nil }
        self.value = trimmed
    }
    public var description: String { "<redacted>" }
    public var debugDescription: String { "<redacted>" }
    /// `dump` and mirrors show no key either.
    public var customMirror: Mirror { Mirror(self, children: ["value": "<redacted>"]) }
}
