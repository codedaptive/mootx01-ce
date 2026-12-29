import FactExtractionKit
import ModelRuntimeKit

extension RuntimeFactExtractor {
    /// Maps a shared-runtime failure from register, reserve, session or
    /// generate to the extractor's error. A runtime that cannot serve the
    /// request now (capacity denied, a backend not here, a package or asset
    /// refused at load, a failed run) is unavailable, so the work stays queued
    /// and is retried; a cancellation is a failed inference. An exhaustive
    /// switch, so a new case cannot compile without a decision.
    /// Rust twin: `map_error`.
    static func mapError(_ failure: RuntimeFailure) -> FactExtractionError {
        switch failure {
        case .requestLimitExceeded:
            .needsSubdivision("native request exceeded the model context or output budget")
        case .malformedOutput:
            .malformedResponse("native worker returned malformed output")
        case .deadlineExceeded:
            .timedOut("runtime deadline exceeded")
        case .reservedMarker:
            .invalidRequest("source or label text holds a reserved prompt marker")
        case .resourceDenied:
            .unavailable("runtime capacity denied")
        case .cancelled:
            .inferenceFailed("runtime request cancelled")
        case .unsupportedPackage, .assetMismatch, .unavailableBackend, .inferenceFailed:
            .unavailable("model runtime: \(MootAIProtocol.runtimeFailureName(failure))")
        }
    }
}
