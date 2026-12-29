import Foundation

/// CONTRACT-06: Outcome of export scope selection.
///
/// Requirement 2: scope selection precedes plan and execution.
/// The daemon issues a `scopeToken` the model passes back to `planExport`;
/// the model never reinterprets scope semantics independently.
public enum ExportScopeOutcome: Sendable, Equatable {
    /// The user selected a scope; the daemon confirmed candidate count.
    case selected(scopeToken: String, candidateCount: Int, description: String)
    /// The user dismissed the scope picker without selecting.
    case cancelled
}
