import Foundation

extension MootAIProtocol {
    /// The wire name of `failure`: its Swift case name. A switch, so a new
    /// case cannot compile without one. Rust twin:
    /// `model_runtime_kit::protocol::runtime_failure_name`.
    public static func runtimeFailureName(_ failure: RuntimeFailure) -> String {
        switch failure {
        case .unsupportedPackage: "unsupportedPackage"
        case .assetMismatch: "assetMismatch"
        case .unavailableBackend: "unavailableBackend"
        case .resourceDenied: "resourceDenied"
        case .cancelled: "cancelled"
        case .deadlineExceeded: "deadlineExceeded"
        case .inferenceFailed: "inferenceFailed"
        case .requestLimitExceeded: "requestLimitExceeded"
        case .malformedOutput: "malformedOutput"
        case .reservedMarker: "reservedMarker"
        }
    }

    /// The failure a wire name stands for; nil for a name no case has.
    /// Rust twin: `model_runtime_kit::protocol::runtime_failure_named`.
    public static func runtimeFailure(named name: String) -> RuntimeFailure? {
        switch name {
        case "unsupportedPackage": .unsupportedPackage
        case "assetMismatch": .assetMismatch
        case "unavailableBackend": .unavailableBackend
        case "resourceDenied": .resourceDenied
        case "cancelled": .cancelled
        case "deadlineExceeded": .deadlineExceeded
        case "inferenceFailed": .inferenceFailed
        case "requestLimitExceeded": .requestLimitExceeded
        case "malformedOutput": .malformedOutput
        case "reservedMarker": .reservedMarker
        default: nil
        }
    }
}
