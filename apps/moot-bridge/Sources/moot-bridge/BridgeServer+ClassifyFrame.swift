import Foundation

extension BridgeServer {
    // MARK: - Frame classification (the boundary)

    /// JSON-RPC 2.0 code for a frame that is not valid JSON at all.
    static let parseErrorCode = -32700
    /// JSON-RPC 2.0 code for valid JSON that is not a valid JSON-RPC envelope.
    static let invalidRequestCode = -32600

    /// Classifies one raw client line into the bridge's three frame dispositions.
    ///
    /// A frame is read by `StrictJSONScan.decode`, which checks it first. `JSONDecoder`
    /// accepts several forms that serde_json refuses, so the strict check is what keeps the
    /// Swift and Rust ports agreeing on which frames are malformed. Failing the check is
    /// `parseError`. Parsing but failing the envelope test (an object, `jsonrpc` equal
    /// to the string `"2.0"`, and a string `method`) is `invalidRequest`. Collapsing the
    /// two codes into one would tell a client "bad JSON" when the JSON was fine and only
    /// the envelope was wrong. A refused frame is answered here and never reaches a
    /// backend, so no backend reply is left unread on its stdout.
    ///
    /// `id` is deliberately tested for PRESENCE, not for non-null: JSON-RPC 2.0
    /// permits an id to be a string, a number, or null, and an explicit
    /// `"id": null` is a request, not a notification.
    ///
    /// Exposed as `static` for direct unit testing without a live BridgeServer.
    static func classifyFrame(_ line: Data) -> FrameDisposition {
        // StrictJSONScan.decode refuses every frame serde_json refuses (trailing commas, leading
        // zeros, lone surrogate escapes, out-of-range numbers) and keeps the last of a repeated
        // key, which JSONDecoder does not.
        let parsed: JSONValue
        do {
            parsed = try StrictJSONScan.decode(line)
        } catch {
            return .reject(code: parseErrorCode,
                           message: "Parse error: client frame is not valid JSON")
        }
        // A non-object (bare array, string, number, bool, null) fails every
        // subscript below, but the object test is written out so the envelope
        // contract is legible rather than implied by JSONValue's subscript.
        guard parsed.objectValue != nil,
              parsed["jsonrpc"]?.stringValue == "2.0",
              let method = parsed["method"]?.stringValue else {
            return .reject(code: invalidRequestCode,
                           message: "Invalid Request: malformed JSON-RPC envelope")
        }
        guard let id = parsed["id"] else { return .notification }
        return .request(parsed: parsed, method: method, id: id)
    }
}
