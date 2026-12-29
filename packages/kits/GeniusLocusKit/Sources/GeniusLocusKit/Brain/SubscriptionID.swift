import Foundation
import LocusKit

/// Identifier minted when `signalSubscribe` registers a callback;
/// returned to the caller so they can later call `signalUnsubscribe`
/// with the same handle.
public struct SubscriptionID: Sendable, Hashable, Codable, RawRepresentable {
    public let rawValue: String

    public init(rawValue: String) {
        self.rawValue = rawValue
    }

    public static func generate() -> SubscriptionID {
        SubscriptionID(rawValue: UUID().uuidString.lowercased())
    }
}
