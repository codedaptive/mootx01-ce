// ObsidianStatus+JSON.swift
// JSON encoding of ObsidianStatus, camelCase keys exactly as the contract defines them.

import Foundation
import AriaMCP
import ServingLib

// iso8601Encode is declared in iso8601Encode.swift (module-level, same module).

extension ObsidianStatus {
    /// Encode to the MCP structured-result shape.
    ///
    /// Status invariants enforced here:
    ///   - checkpointAt and recordCount are encoded together or not at all.
    ///   - pendingCount and totalCount are encoded together or not at all.
    func toJSONValue() -> JSONValue {
        var dict: [String: JSONValue] = [:]
        switch self {
        case .starting:
            dict["state"] = .string("starting")
            // No checkpoint fields (starting = fresh, no prior sync).

        case .scanning:
            dict["state"] = .string("scanning")

        case let .synchronizing(pendingCount, totalCount, checkpointAt, recordCount):
            dict["state"] = .string("synchronizing")
            // pendingCount and totalCount appear together (both or neither).
            if let p = pendingCount, let t = totalCount {
                // Invariant: pendingCount <= totalCount (enforced by coordinator).
                dict["pendingCount"] = .integer(Int64(p))
                dict["totalCount"] = .integer(Int64(t))
            }
            // Common fields: both present or both absent.
            encodeCheckpoint(into: &dict, checkpointAt: checkpointAt, recordCount: recordCount)

        case let .idle(checkpointAt, recordCount):
            dict["state"] = .string("idle")
            encodeCheckpoint(into: &dict, checkpointAt: checkpointAt, recordCount: recordCount)

        case let .waiting(until, checkpointAt, recordCount):
            dict["state"] = .string("waiting")
            if let u = until { dict["until"] = .string(iso8601Encode(u)) }
            encodeCheckpoint(into: &dict, checkpointAt: checkpointAt, recordCount: recordCount)

        case let .paused(checkpointAt, recordCount):
            dict["state"] = .string("paused")
            encodeCheckpoint(into: &dict, checkpointAt: checkpointAt, recordCount: recordCount)

        case let .interrupted(reason, retryable, checkpointAt, recordCount):
            dict["state"] = .string("interrupted")
            dict["reason"] = .string(reason)
            dict["retryable"] = .bool(retryable)
            encodeCheckpoint(into: &dict, checkpointAt: checkpointAt, recordCount: recordCount)

        case let .blocked(reason, checkpointAt, recordCount):
            dict["state"] = .string("blocked")
            dict["reason"] = .string(reason)
            encodeCheckpoint(into: &dict, checkpointAt: checkpointAt, recordCount: recordCount)

        case let .failed(reason, retryable, checkpointAt, recordCount):
            dict["state"] = .string("failed")
            dict["reason"] = .string(reason)
            dict["retryable"] = .bool(retryable)
            encodeCheckpoint(into: &dict, checkpointAt: checkpointAt, recordCount: recordCount)
        }
        return obsidianMcpResult(dict)
    }

    /// Encode checkpointAt and recordCount together — both or neither.
    ///
    /// Contract invariant: these two common fields are BOTH present or BOTH absent.
    /// Encoding one without the other is a contract violation, so if either is nil,
    /// both are omitted here.
    private func encodeCheckpoint(
        into dict: inout [String: JSONValue],
        checkpointAt: Date?,
        recordCount: Int?
    ) {
        guard let ca = checkpointAt, let rc = recordCount else { return }
        dict["checkpointAt"] = .string(iso8601Encode(ca))
        dict["recordCount"] = .integer(Int64(rc))
    }
}
