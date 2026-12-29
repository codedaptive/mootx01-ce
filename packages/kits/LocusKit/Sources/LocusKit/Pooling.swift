import Foundation
import PersistenceKit
import SubstrateTypes

/// Pooling strategy an encoder applies over its token states.
public enum Pooling: String, Sendable, Equatable, Codable {
    /// Mean over the token states (all-MiniLM-L6-v2, bge-small).
    case mean
    /// The [CLS] token state.
    case cls
}
