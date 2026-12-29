import Foundation

/// CONTRACT-06: Outcome of export destination selection.
///
/// Requirement 2: destination selection precedes scope, plan, and execution.
/// Data does not leave the estate until after execution is daemon-accepted.
public enum ExportDestinationOutcome: Sendable, Equatable {
    /// The user selected a destination and the daemon accepted it.
    case selected(destinationURL: URL)
    /// The user dismissed without selecting.
    case cancelled
    /// Selection was denied.
    case denied(reason: String)
}
