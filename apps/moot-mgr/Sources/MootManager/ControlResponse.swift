// ControlResponse.swift
//
// The pre-encoded control-verb response envelope `applyControl` returns.

import Foundation

// MARK: - ControlResponse (uniform envelope for applyControl)

/// A pre-encoded control-verb response: the JSON body plus the `ok` flag that
/// picks the HTTP status code. The gated control surfaces (`handleControl` over
/// HTTP, `ControlChannel.serve` over UDS) both call `applyControl` and need ONE
/// encode path even though different verbs return different result shapes —
/// `ControlResult` (monitoring/retention) vs `EstateAdminResult` (admin). The
/// envelope encodes the concrete result once, here, so the call sites stay shape-
/// agnostic: they read `ok` for the status and write `json` verbatim.
public struct ControlResponse: Sendable {
    /// Whether the verb succeeded (drives the HTTP status: 200 vs 400).
    public let ok: Bool
    /// The encoded JSON body of the concrete result (sorted-keys, compact).
    public let json: Data

    /// Wrap a concrete `Encodable` result, encoding it once. A failed encode
    /// degrades to a minimal `{"ok":false,…}` body so a surface never sends
    /// empty bytes.
    public static func of<T: Encodable>(_ result: T) -> ControlResponse {
        // `ok` is recovered from the encoded JSON so the envelope does not need a
        // shared protocol across the two result types: both encode an "ok" key.
        if let data = try? APIJSON.encode(result),
           let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
           let ok = obj["ok"] as? Bool {
            return ControlResponse(ok: ok, json: data)
        }
        return ControlResponse(ok: false, json: Data(#"{"ok":false,"detail":"encode"}"#.utf8))
    }

    private init(ok: Bool, json: Data) {
        self.ok = ok
        self.json = json
    }
}
