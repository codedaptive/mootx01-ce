// MARK: - SubstrateError

import Foundation

/// A failure of a substrate operation behind the `RecipeSubstrate` seam
/// (derive / capture / benchmark / recall). Substrate-agnostic: a live
/// adapter maps the underlying GLK / estate error into `operation` + `detail`.
/// The deterministic test fake never errors.
public struct SubstrateError: Error, Sendable, Equatable, CustomStringConvertible {
    /// The seam operation that failed (e.g. "derive_branch", "capture",
    /// "benchmark", "recall").
    public let operation: String
    /// Textual cause from the underlying substrate error.
    public let detail: String

    /// Construct a substrate error from an operation name and a textual cause.
    public init(operation: String, detail: String) {
        self.operation = operation
        self.detail = detail
    }

    /// Renders as `"SubstrateError.{operation}: {detail}"`.
    public var description: String {
        "SubstrateError.\(operation): \(detail)"
    }
}
