import AriaMCPWire
import ServingLib

/// A failed placement (node-name) read under a memory record, carrying the
/// storage error. `file` and `get` answer the one fixed refusal for the
/// situation (ARIA_MCP_SPEC.md § 7.3) and log the cause to stderr only
/// (§ 6.1); `search` rethrows `underlying` unchanged.
/// `moot_move_memory`'s stored-wing lookup answers `mutation_unavailable` (§ 7.3).
/// Any other direct caller of the backend's get/file/search that does not render the placement refusal must rethrow `underlying`.
struct AriaV2MemoryPlacementUnavailable: Error {
    let underlying: any Error

    func refusal(tool: String) -> JSONValue {
        Logging.stderr.log("[aria-mcp] \(tool) placement lookup failed: \(String(describing: underlying))")
        return AriaV2Envelope.refusal(tool: tool, error: .init(
            code: "estate_unavailable",
            message: "The memory's placement is unavailable in the selected estate.",
            retryable: false))
    }
}
