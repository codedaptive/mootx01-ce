import Foundation

public enum LocalExecutionRequest: String, Codable, Sendable {
    case backgroundBatch
    /// An explicit caller request, never inferred from app visibility.
    case foregroundSingleSource
}
