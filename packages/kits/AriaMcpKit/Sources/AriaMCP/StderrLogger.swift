import Foundation

/// A tiny writer that prints a single line to stderr per call. Wraps
/// `FileHandle.standardError` so callers do not have to construct one
/// themselves and the writes go through one place.
public struct StderrLogger: Sendable {

    public init() {}

    /// Test seam: when set for the current task, `log` also hands it each line
    /// it writes, without the trailing newline.
    @TaskLocal static var lineObserver: (@Sendable (String) -> Void)?

    /// Write `message` to stderr terminated by a newline. Failures
    /// are intentionally swallowed: there is no logging-of-logger
    /// recursion to chase here, and a failed stderr write is the rare
    /// case where doing nothing is the right move.
    public func log(_ message: String) {
        Self.lineObserver?(message)
        var line = message
        line.append("\n")
        guard let data = line.data(using: .utf8) else { return }
        try? FileHandle.standardError.write(contentsOf: data)
    }
}
