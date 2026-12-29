import Foundation

/// A JSON value as the export manifest codec holds it.
///
/// A number keeps the literal text it was read as, not a `Double`: a key this
/// codec does not know (an integer past 2^53, `7.0`, `1e2`) is written back by a
/// merge exactly as it was read.
enum ManifestJSONValue: Sendable, Equatable {
    case null
    case bool(Bool)
    /// The JSON number literal, exactly as read.
    case number(String)
    case string(String)
    case array([ManifestJSONValue])
    case object([String: ManifestJSONValue])
}
