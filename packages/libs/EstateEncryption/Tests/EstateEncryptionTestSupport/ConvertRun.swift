import Foundation

/// One run of the binary: the exit status, which is nil when a signal ended the process (a trap
/// or a crash, which the contract forbids), and the exact bytes written to stdout and stderr.
public struct ConvertRun {
    public let exitCode: Int32?
    public let stdout: Data
    public let stderr: Data

    public var stdoutText: String { String(decoding: stdout, as: UTF8.self) }
    public var stderrText: String { String(decoding: stderr, as: UTF8.self) }
}
