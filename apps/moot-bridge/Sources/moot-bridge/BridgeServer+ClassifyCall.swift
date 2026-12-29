extension BridgeServer {
    /// Classifies a tools/call by tool name against a verbMap. Returns the call
    /// type, or nil when the tool name matches neither verb (unclassifiable → no
    /// secondary fan-out, served from primary alone).
    ///
    /// Exposed as `static` for direct unit testing without a live BridgeServer.
    static func classifyCall(toolName: String, verbMap: VerbMap) -> BridgeCallType? {
        if toolName == verbMap.write { return .write }
        if toolName == verbMap.query { return .query }
        return nil
    }
}
