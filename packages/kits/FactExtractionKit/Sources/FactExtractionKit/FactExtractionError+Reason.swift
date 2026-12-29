import Foundation

public extension FactExtractionError {
    var reason: String {
        switch self {
        case .unavailable(let text),
             .invalidRequest(let text),
             .inferenceFailed(let text),
             .malformedResponse(let text),
             .needsSubdivision(let text),
             .timedOut(let text):
            text
        }
    }
}
