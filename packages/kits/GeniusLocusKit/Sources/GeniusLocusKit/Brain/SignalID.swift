import Foundation
import LocusKit

/// Identifier minted when a signal is registered. Returned from
/// `registerStandingSignal` and used as the handle for every other
/// `signal*` call.
///
/// Stable across the lifetime of a kit instance; not persisted.
public struct SignalID: Sendable, Hashable, Codable, RawRepresentable {
    public let rawValue: String

    public init(rawValue: String) {
        self.rawValue = rawValue
    }

    /// Fresh identifier as a lowercase UUID string. Matches the
    /// shape used by QueueKit's `JobID.generate` for legibility in
    /// joined diagnostics.
    public static func generate() -> SignalID {
        SignalID(rawValue: UUID().uuidString.lowercased())
    }
}
