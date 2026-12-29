// LifecycleMCPResponse.swift
// The estate-lifecycle MCP content/structuredContent envelope expected by the ARIA_MCPDispatcher (CORE-03).

import Foundation
import AriaMCP
import ServingLib

/// Wraps an `EstateLifecycleState` dict in the MCP tools/call result shape:
/// `{ "content": [{"type":"text","text":"<json>"}], "structuredContent": {...} }`.
///
/// The `content` text frame is JSON-serialised with sorted keys so that
/// shape-validation tests and digest checks get a deterministic byte order.
/// The `structuredContent` object carries the typed result for schema-aware
/// clients.
enum LifecycleMCPResponse {

    /// Build the MCP envelope for the given state dict.
    /// Returns `.object([:])` on the (unreachable) JSON serialisation failure.
    static func wrap(_ state: [String: JSONValue]) -> JSONValue {
        // Build a Foundation dict for JSONSerialization.
        let jsonText: String
        if let data = try? JSONSerialization.data(
            withJSONObject: state.mapValues { $0.foundationObject },
            options: [.sortedKeys]
        ) {
            jsonText = String(decoding: data, as: UTF8.self)
        } else {
            // Unreachable: all leaf values are strings/bools/integers.
            jsonText = "{}"
        }
        return .object([
            "content": .array([
                .object(["type": .string("text"), "text": .string(jsonText)])
            ]),
            "structuredContent": .object(state),
        ])
    }
}
