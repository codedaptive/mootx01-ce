import Foundation

public enum MatrixRefreshPhase: String, Sendable, Codable {
    case idle, queued, running, deferred, failed
}
