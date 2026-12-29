// McpOneShotError.swift
//
// One-shot MCP-over-stdio: the errors a one-shot call surfaces. Overview: McpOneShot.swift.

import Foundation

/// Errors surfaced by `McpOneShot.subprocessCall`.
public enum McpOneShotError: Error, CustomStringConvertible {
    /// The subprocess exited (or closed stdout) without emitting a
    /// response frame whose id matches the request's id.
    case noResponse
    /// A frame could not be written: the subprocess exited, or closed its
    /// stdin, before reading it (EPIPE), or its stdin could not be marked
    /// `F_SETNOSIGPIPE`.
    case writeFailed(String)

    public var description: String {
        switch self {
        case .noResponse:
            return "no response received from serve subprocess"
        case .writeFailed(let reason):
            return "could not write to serve subprocess: \(reason)"
        }
    }
}
