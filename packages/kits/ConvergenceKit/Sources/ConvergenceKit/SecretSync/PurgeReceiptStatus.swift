import Foundation

/// A purge receipt is admissible only when every required category completed.
public enum PurgeReceiptStatus: String, Sendable, Codable, Hashable {
    case completed
    case partial
    case failed
}
