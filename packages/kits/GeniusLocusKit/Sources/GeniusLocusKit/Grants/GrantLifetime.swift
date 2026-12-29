import Foundation

/// How long a grant lives, per §7.
///
/// `Codable` reads and writes the type-tagged wire form of the
/// `lifetime_json` column (`GrantWireForm`), with an `until` deadline as
/// ISO-8601 UTC text at millisecond precision. The conformance is written out
/// in `GrantLifetime+WireForm.swift`, not synthesized.
public enum GrantLifetime: Sendable, Codable, Equatable {
    case permanent
    case until(Date)
    /// Decay window in seconds, measured from `issuedAt`.
    case decayWindow(seconds: Int)

    /// Deterministic token for the signing payload.
    var signingToken: String {
        switch self {
        case .permanent:               return "permanent"
        case .until(let date):         return "until:\(date.timeIntervalSinceReferenceDate)"
        case .decayWindow(let seconds): return "decay:\(seconds)"
        }
    }

    /// The instant this lifetime expires relative to `issuedAt`, or
    /// `nil` if it never expires. `decayWindow` is measured from
    /// `issuedAt`; `until` is absolute and ignores `issuedAt`.
    func expiry(issuedAt: Date) -> Date? {
        switch self {
        case .permanent:                return nil
        case .until(let date):          return date
        case .decayWindow(let seconds): return issuedAt.addingTimeInterval(TimeInterval(seconds))
        }
    }
}
