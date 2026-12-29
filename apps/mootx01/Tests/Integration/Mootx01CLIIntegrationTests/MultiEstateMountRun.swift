// MultiEstateMountRun.swift
//
// What one `MultiEstateMountCLI.run` returns, and the recorder for the platform-log
// entries it captures.

#if os(macOS)
import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

/// One in-process run of the CLI: the exit code the process would return, the
/// exact bytes it wrote to each stream, and the platform-log entries it wrote.
struct MultiEstateMountRun: Sendable {
    /// The exit code. `-1` when the run did not finish.
    let exit: Int32
    let stdout: String
    let stderr: String
    /// True when the run had not finished when its timeout expired.
    let timedOut: Bool
    /// The platform-log entries the run wrote, in order, as the sink seam
    /// (`ServeMounts.platformLogSink`) received them instead of OSLog.
    let platformLog: [ServeMounts.PlatformLogEntry]
}

/// Holds the platform-log entries a run wrote through the sink seam.
final class PlatformLogRecorder: @unchecked Sendable {
    private let lock = NSLock()
    private var entries: [ServeMounts.PlatformLogEntry] = []

    func record(_ entry: ServeMounts.PlatformLogEntry) { lock.withLock { entries.append(entry) } }
    var value: [ServeMounts.PlatformLogEntry] { lock.withLock { entries } }
}

#endif
