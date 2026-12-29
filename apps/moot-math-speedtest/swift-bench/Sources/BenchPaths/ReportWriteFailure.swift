// BenchPaths/ReportWriteFailure.swift
//
// The runtime failure a bench report write maps to, used by fdc-bench.

/// The exit code and diagnostic for a report that could not be encoded or written.
public struct ReportWriteFailure: Equatable {
    public let exitCode: Int32
    public let message: String

    /// Creates a report failure with its process exit code and stderr diagnostic.
    public init(exitCode: Int32, message: String) {
        self.exitCode = exitCode
        self.message = message
    }
}
