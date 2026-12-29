/// A failed placement (node-name) read under the estate map. The provider
/// throws it after logging the cause to stderr (ARIA_MCP_SPEC.md § 6.1); the
/// service answers the one fixed refusal for the situation (§ 7.3), so the
/// cause never reaches the wire.
struct AriaV2EstateMapPlacementUnavailable: Error {
    static let refusal = AriaV2OperationalRefusal(
        code: "estate_unavailable",
        message: "The selected estate could not complete estate map.",
        retryable: true)
}
