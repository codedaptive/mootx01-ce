import AriaMCPWire
import ServingLib

/// The success and refusal envelopes, and the refusal `meta` the dispatcher adds.
extension AriaV2Envelope {
    public static func success(
        tool: String,
        effect: AriaV2OperationEffect,
        data: JSONValue,
        meta: [String: JSONValue] = [:],
        compactText: String
    ) -> JSONValue {
        var mergedMeta = meta
        mergedMeta["effect"] = .string(effect.rawValue)

        return .object([
            "content": .array([
                .object([
                    "type": .string("text"),
                    "text": .string(AriaV2Envelope.compactText(compactText)),
                ]),
            ]),
            "structuredContent": .object([
                "surface_version": .string(surfaceVersion),
                "tool": .string(tool),
                "data": data,
                "meta": .object(mergedMeta),
            ]),
            "isError": .bool(false),
        ])
    }

    /// A refusal envelope. With `effect`, it carries the `meta` its service
    /// can name (`effect` and `completeness`); `withRefusalMeta` adds the
    /// dispatcher's members at the boundary either way.
    public static func refusal(
        tool: String,
        error: AriaV2OperationalRefusal,
        effect: AriaV2OperationEffect? = nil
    ) -> JSONValue {
        var errorObject: [String: JSONValue] = [
            "code": .string(error.code),
            "message": .string(error.message),
            "retryable": .bool(error.retryable),
        ]
        if let recovery = error.recovery {
            errorObject["recovery"] = recovery
        }
        if let data = error.data {
            errorObject["data"] = data
        }
        var structured: [String: JSONValue] = [
            "surface_version": .string(surfaceVersion),
            "tool": .string(tool),
            "error": .object(errorObject),
        ]
        if let effect {
            structured["meta"] = .object([
                "effect": .string(effect.rawValue),
                "completeness": .string("incomplete"),
            ])
        }

        return .object([
            "content": .array([
                .object([
                    "type": .string("text"),
                    "text": .string(compactText(error.message)),
                ]),
            ]),
            "structuredContent": .object(structured),
            "isError": .bool(true),
        ])
    }

    /// Give a refusal envelope its `meta`, the four members it carries:
    /// `build_id`, `capability_digest`, `effect`
    /// (the tool's catalog effect) and `completeness` (`incomplete`). A
    /// refusal that names the capability digest lets a client spot a stale
    /// catalog. `refusal(tool:error:)` cannot attach it, because the build
    /// id and digest belong to the dispatcher, so every v2 refusal gains it
    /// at the boundary it leaves through: the selected dispatcher (frozen
    /// refusal and core result, before egress, so the trailing serialized
    /// block carries it) and the first-party provider executor. The four
    /// members are written over any a service already put in the refusal's
    /// `meta`, so the dispatcher's values win. A success result or a JSON-RPC
    /// error is returned unchanged.
    public static func withRefusalMeta(
        _ result: JSONValue,
        buildID: String,
        capabilityDigest: String,
        effect: AriaV2OperationEffect
    ) -> JSONValue {
        guard case .object(var envelope) = result,
              envelope["isError"] == .bool(true),
              case .object(var structured)? = envelope["structuredContent"],
              structured["error"] != nil
        else { return result }
        var meta = structured["meta"]?.objectValue ?? [:]
        meta["build_id"] = .string(buildID)
        meta["capability_digest"] = .string(capabilityDigest)
        meta["effect"] = .string(effect.rawValue)
        meta["completeness"] = .string("incomplete")
        structured["meta"] = .object(meta)
        envelope["structuredContent"] = .object(structured)
        return .object(envelope)
    }
}
