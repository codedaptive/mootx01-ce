import Foundation

extension BridgeServer {
    /// Translates a primary-side tools/call into a secondary-side tools/call by
    /// extracting the variable argument from the client's call under the primary's
    /// arg-role key, then rebuilding the call with the secondary's tool name, arg
    /// key, and constantArgs. Returns nil when the content/query cannot be
    /// extracted (the call is then counted as a secondary failure, never sent).
    ///
    /// The `freshID` becomes the JSON-RPC id — never the client's original id —
    /// so the secondary transport's id space stays disjoint. The returned Data is
    /// a complete newline-free JSON-RPC tools/call ready for
    /// `RawMCPBackend.sendAndReceive`.
    ///
    /// Exposed as `static` for direct unit testing without a live BridgeServer.
    static func translateCall(clientParsed: JSONValue?,
                              callType: BridgeCallType,
                              primaryVerbMap: VerbMap,
                              secondaryVerbMap: VerbMap,
                              freshID: Int) -> Data? {
        guard let clientArgs = clientParsed?["params"]?["arguments"]?.objectValue else {
            return nil
        }

        // Start with the secondary's constantArgs (its fixed write context, e.g.
        // mootx01's `location` or MemPalace's `wing`+`room`).
        var secondaryArgs: [String: JSONValue] = Dictionary(
            uniqueKeysWithValues: secondaryVerbMap.constantArgs.map { ($0.key, JSONValue.string($0.value)) }
        )

        let secondaryTool: String
        switch callType {
        case .write:
            // Extract content under the primary's contentArg; inject under the
            // secondary's. Without content there is nothing to mirror → nil.
            guard let value = clientArgs[primaryVerbMap.contentArg] else { return nil }
            secondaryArgs[secondaryVerbMap.contentArg] = value
            // A write tool that requires a subject gets one derived from the
            // content when the client's call carries none under that key.
            if let subjectArg = secondaryVerbMap.subjectArg, secondaryArgs[subjectArg] == nil {
                if let given = clientArgs[subjectArg], given.stringValue != nil {
                    secondaryArgs[subjectArg] = given
                } else if let text = value.stringValue {
                    secondaryArgs[subjectArg] = .string(Self.derivedSubject(from: text))
                }
            }
            secondaryTool = secondaryVerbMap.write
        case .query:
            // Queries are not fanned out in normal operation (reads are
            // primary-only), but the translation is defined for completeness and
            // unit-testability. Map query text from primary key to secondary key.
            guard let value = clientArgs[primaryVerbMap.queryArg] else { return nil }
            secondaryArgs[secondaryVerbMap.queryArg] = value
            secondaryTool = secondaryVerbMap.query
        }

        let envelope = JSONValue.object([
            "jsonrpc": .string("2.0"),
            "id":      .number(Double(freshID)),
            "method":  .string("tools/call"),
            "params":  .object([
                "name":      .string(secondaryTool),
                "arguments": .object(secondaryArgs),
            ]),
        ])
        return try? JSONEncoder().encode(envelope)
    }
}
