import Foundation

public extension FactExtractionError {
    var isFamilyLocalFailure: Bool {
        switch self { case .malformedResponse, .needsSubdivision: true; default: false }
    }
    var code: String {
        switch self {
        case .unavailable: "unavailable"
        case .invalidRequest: "invalidRequest"
        case .inferenceFailed: "inferenceFailed"
        case .malformedResponse: "malformedResponse"
        case .needsSubdivision: "needsSubdivision"
        case .timedOut: "timedOut"
        }
    }
    static func fromWire(code: String?, message: String) -> Self {
        switch code {
        // mootai answers `waiting` (the engine refused the model) and
        // `modelOff` (the child hosts no such model); both leave the work queued.
        case "unavailable", "waiting", "modelOff": .unavailable(message)
        case "invalidRequest": .invalidRequest(message)
        case "malformedResponse": .malformedResponse(message)
        case "needsSubdivision": .needsSubdivision(message)
        case "timedOut": .timedOut(message)
        default: .inferenceFailed(message)
        }
    }
}
