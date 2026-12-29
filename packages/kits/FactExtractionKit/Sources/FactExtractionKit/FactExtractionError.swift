import Foundation

public enum FactExtractionError: Error, Sendable, Equatable {
    case unavailable(String)
    case invalidRequest(String)
    case inferenceFailed(String)
    case malformedResponse(String)
    /// Context overflow or output exhaustion: retry a smaller source-exact slice.
    case needsSubdivision(String)
    case timedOut(String)
}
