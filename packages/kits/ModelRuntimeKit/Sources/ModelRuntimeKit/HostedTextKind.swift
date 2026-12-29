import Foundation

/// Which entry of a span encoder a text goes through: `query` adds the model's
/// query prefix, `span` its document prefix.
public enum HostedTextKind: String, Sendable, Equatable, Codable {
    case query
    case span
}
