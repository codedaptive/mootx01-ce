// BotLinkOutcome.swift
//
// The result of one botLink operation.

import Foundation

/// The result of one botLink operation: the single JSON value for stdout
/// (nil = empty stdout, e.g. a notification frame) plus the process exit
/// code from the normative table in BotLink.swift's header.
public struct BotLinkOutcome {
    /// The one JSON value to print to stdout, or `nil` for empty stdout.
    public let stdoutJSON: Any?
    /// Process exit code: 0, 1, 2, or 64 per the table in BotLink.swift's header.
    public let exitCode: Int32

    public init(stdoutJSON: Any?, exitCode: Int32) {
        self.stdoutJSON = stdoutJSON
        self.exitCode = exitCode
    }
}
