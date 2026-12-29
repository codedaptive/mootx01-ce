import AriaMCPWire
import ServingLib

// MARK: - Result helpers

extension ToolDispatcher {
    /// MCP `tools/call` success result with a single text content block.
    public static func textResult(_ text: String) -> JSONValue {
        textResultBlocks([text])
    }

    /// MCP `tools/call` success result carrying several text blocks, in order.
    ///
    /// Used where a machine-readable payload travels alongside the prose
    /// receipt (`moot_json_import` with `return_id_map`): the reader parses one
    /// block whole rather than scraping structure out of a sentence.
    ///
    /// Deliberately NOT an overload of `textResult(_:)`. Overloading on
    /// `String` vs `[String]` forces the type-checker to weigh both candidates
    /// at every call site, and the long `+`-chained receipt strings in the
    /// runner files exceed its time budget when it has to.
    public static func textResultBlocks(_ blocks: [String]) -> JSONValue {
        .object([
            "content": .array(blocks.map { block in
                .object([
                    "type": .string("text"),
                    "text": .string(block),
                ])
            }),
            "isError": .bool(false),
        ])
    }

    /// MCP `tools/call` failure result. Substrate refusals come back
    /// here rather than as JSON-RPC errors so the client retains the
    /// call ID and can render the message in a tool-output panel.
    public static func errorResult(_ text: String) -> JSONValue {
        .object([
            "content": .array([
                .object([
                    "type": .string("text"),
                    "text": .string(text),
                ])
            ]),
            "isError": .bool(true),
        ])
    }
}
