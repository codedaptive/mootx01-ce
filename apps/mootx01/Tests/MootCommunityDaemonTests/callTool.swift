// callTool.swift
//
// The tool-call helper that the CommunityCaptureTests*.swift and CommunityEstateLifecycleTests*.swift files share.

import Testing
import Foundation
@testable import AriaMCP
import ServingLib

/// Execute a tool call through the dispatcher and return structuredContent.
/// Records an issue and returns nil if the response is not a success result.
func callTool(
    _ dispatcher: ARIA_MCPDispatcher,
    name: String,
    arguments: JSONValue = .object([:])
) async -> [String: JSONValue]? {
    let req = JSONRPCRequest(
        id: .integer(1),
        method: "tools/call",
        params: .object(["name": .string(name), "arguments": arguments])
    )
    let resp = await dispatcher.handle(req)
    guard let r = resp, case .result(let result) = r.payload else {
        Issue.record("Expected result for \(name), got: \(String(describing: resp))")
        return nil
    }
    guard case .object(let outer) = result,
          case .object(let sc) = outer["structuredContent"] else {
        Issue.record("No structuredContent for \(name): \(result)")
        return nil
    }
    return sc
}
