import Foundation
import AriaMCPWire
import ServingLib

/// Text appended to a finished envelope: the trailing structured block, the
/// coaching hint and the periodic coaching block.
extension AriaV2Envelope {
    /// Append the serialized structured payload as the LAST text block of a v2
    /// result (MCP tools specification, Structured Content: "a tool that
    /// returns structured content SHOULD also return the serialized JSON in a
    /// TextContent block").
    ///
    /// Why this exists: Claude Desktop hands the model only the `content` text
    /// blocks and ignores `structuredContent`; Claude Code does the reverse.
    /// Without a trailing block, every v2 read (estate map, status, drains,
    /// help, journal, recall rows) would reach Desktop as one completion
    /// sentence. The serialized payload as a trailing block gives a text-only
    /// client the whole answer while `content[0]` keeps its compact line, its
    /// hint and its coaching block for the clients and tests that read those.
    ///
    /// Runs as the last egress transform (position 40, after `report_withheld`
    /// at 30) so the serialized block reflects every earlier egress edit,
    /// including redaction. Applied to refusals as well: their structured
    /// error is data a text-only client needs. Serialization is sorted-key
    /// and slash-unescaped, so the Rust twin (`render::append_structured_text`)
    /// produces the same bytes. Idempotent: an identical trailing block is
    /// not appended twice. A result without `structuredContent` (nothing to
    /// serialize) or one that cannot be serialized is returned unchanged.
    public static func appendStructuredText(_ result: JSONValue) -> JSONValue {
        let options: JSONSerialization.WritingOptions = [.sortedKeys, .withoutEscapingSlashes]
        guard case .object(var envelope) = result,
              let structured = envelope["structuredContent"],
              let serialized = drainingAutoreleasePool({
                  (try? JSONSerialization.data(
                      withJSONObject: structured.foundationObject, options: options))
                      .flatMap { String(data: $0, encoding: .utf8) }
              })
        else { return result }
        var blocks: [JSONValue] = []
        if case .array(let existing) = envelope["content"] { blocks = existing }
        if case .object(let last)? = blocks.last,
           case .string(let text)? = last["text"], text == serialized {
            return result
        }
        blocks.append(.object(["type": .string("text"), "text": .string(serialized)]))
        envelope["content"] = .array(blocks)
        return .object(envelope)
    }

    /// Attach a coaching hint to a non-error v2 result envelope (§12.5).
    ///
    /// Two mutations, both guarded by `isError` check:
    /// 1. `structuredContent["hint"]` — top-level string sibling of "data" and "meta",
    ///    present ONLY when a hint fires, absent otherwise.
    /// 2. `content[0].text` — `"\nhint: <text>"` appended AFTER the 512 Unicode-scalar
    ///    body clamp. The hint line itself is not clamped.
    ///
    /// Never on a refusal (`isError:true`). Safe to call unconditionally — re-checks
    /// the flag so call-order is not load-bearing.
    public static func applyHint(_ hint: String, to result: JSONValue) -> JSONValue {
        guard case .object(var envelope) = result else { return result }
        // Re-check: never mutate an error result.
        if case .bool(true) = envelope["isError"] { return result }

        // 1. structuredContent["hint"]
        if case .object(var sc) = envelope["structuredContent"] {
            sc["hint"] = .string(hint)
            envelope["structuredContent"] = .object(sc)
        }

        // 2. content[0].text — append "\nhint: <text>" after the 512-scalar body.
        if case .array(var contentArray) = envelope["content"],
           !contentArray.isEmpty,
           case .object(var firstItem) = contentArray[0],
           case .string(let existing) = firstItem["text"] {
            firstItem["text"] = .string(existing + "\nhint: " + hint)
            contentArray[0] = .object(firstItem)
            envelope["content"] = .array(contentArray)
        }

        return .object(envelope)
    }

    /// Append a periodic coaching block to `content[0].text` of a non-error v2
    /// result envelope (ARIA_MCP_INTERFACE §12.4 periodic coaching block).
    ///
    /// Unlike `applyHint`, the block has no `structuredContent` key — it is text only,
    /// appended after any hint line already present. Never on a refusal.
    ///
    /// Called at the v2 dispatcher choke point when `modeSessionState.shouldCoach()`
    /// returns `true`. Gated by the caller, but re-checks `isError` for safety.
    public static func applyCoachingBlock(_ block: String, to result: JSONValue) -> JSONValue {
        guard case .object(var envelope) = result else { return result }
        // Re-check: never mutate an error result.
        if case .bool(true) = envelope["isError"] { return result }

        // Append coaching block to content[0].text after any hint already present.
        if case .array(var contentArray) = envelope["content"],
           !contentArray.isEmpty,
           case .object(var firstItem) = contentArray[0],
           case .string(let existing) = firstItem["text"] {
            firstItem["text"] = .string(existing + "\n" + block)
            contentArray[0] = .object(firstItem)
            envelope["content"] = .array(contentArray)
        }

        return .object(envelope)
    }
}
