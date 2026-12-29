import Foundation

public enum DerivationDisposition: String, Codable, Sendable {
    case ready, accepted, waiting, stale, refused, invalid, retained
}
