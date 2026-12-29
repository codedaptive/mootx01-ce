import Foundation
import FactExtractionKit

/// The pause and refused-key classes of a failure (`JevFactJudge`).
extension JevJudgeFailure {
    /// Whether the failure names the service or the path to it, which pauses
    /// Jev (`JevFactJudge.pauseSeconds`).
    var pausesJev: Bool {
        switch self {
        case .offline, .timeout, .rateLimited, .transport: return true
        case .redirect, .oversized, .malformed, .status: return false
        }
    }

    /// Whether the service refused the key (HTTP 401 or 403): no text is sent
    /// with that key again until the estate holds another.
    var rejectsKey: Bool {
        if case .status(let code) = self { return code == 401 || code == 403 }
        return false
    }
}
