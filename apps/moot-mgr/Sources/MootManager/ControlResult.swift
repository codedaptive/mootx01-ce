// ControlResult.swift
//
// The result of a gated control verb, over HTTP and the UDS control surface.

import Foundation

// MARK: - ControlResult (POST /api/control/* and UDS responses)

/// Result of a gated control verb. Returned as JSON over both the token+Origin
/// HTTP control surface and the UDS control surface.
public struct ControlResult: Codable, Sendable, Equatable {
    /// Whether the verb was applied.
    public let ok: Bool
    /// Human-readable detail (e.g. "monitoring: ON", "retention: 3600s").
    public let detail: String

    public init(ok: Bool, detail: String) {
        self.ok = ok
        self.detail = detail
    }
}
