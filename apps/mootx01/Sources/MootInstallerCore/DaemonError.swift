// DaemonError.swift
//
// Harness Memory Mode: errors from daemon communication. Overview: HarnessMemoryPaths.swift.

import Foundation

/// Errors surfaced by `LiveDaemonClient`.
public enum DaemonError: Error, Sendable {
    /// The HTTP response status code was not 200.
    case httpError(Int)
    /// The response body could not be decoded as JSON-RPC 2.0, or a tool
    /// result lacked a field the contract requires (a list page without
    /// `has_more`, a get without a parsable record).
    case parseError
    /// The daemon said no. Two frame shapes map to this one case:
    ///   - an ARIA v2 refusal: HTTP 200, no JSON-RPC error, `result.isError`
    ///     true and `result.structuredContent.error` carrying the code
    ///     (`code` is empty when the frame names none);
    ///   - a top-level JSON-RPC `error` object: `code` is `"rpc_error"`.
    /// A refusal is never an empty result; callers decide per code what to do.
    case refused(code: String, message: String)
}
