import AriaMCPWire
import ServingLib

/// One concern's contribution to the chain.
///
/// A concern may declare any combination of transform, ingress, and egress hooks,
/// or none. Each phase has an independent position space: a transform position
/// of 10, an ingress position of 10, and an egress position of 10 are all
/// unrelated. Ordering within each chain is by ascending position; duplicate
/// positions within a chain are rejected at `AriaV2CallChain.init`.
public struct AriaV2ChainRegistration: Sendable {
    public let concernName: String
    /// Transform hook: runs before argument decode so a hook can remove a key
    /// the strict decoder rejects. Returns the mutated arguments.
    public let transform: (position: Int, hook: @Sendable (String, JSONValue) async throws -> JSONValue)?
    /// Ingress (record) hook: runs after decode and after the frozen guard, before
    /// the handler. Returns mutated arguments and optional per-concern state.
    public let ingress: (position: Int, hook: @Sendable (String, JSONValue) async throws -> (JSONValue, JSONValue?))?
    public let egress: (position: Int, hook: AriaV2EgressHook)?

    public init(
        concernName: String,
        transform: (position: Int, hook: @Sendable (String, JSONValue) async throws -> JSONValue)? = nil,
        ingress: (position: Int, hook: @Sendable (String, JSONValue) async throws -> (JSONValue, JSONValue?))? = nil,
        egress: (position: Int, hook: AriaV2EgressHook)? = nil
    ) {
        self.concernName = concernName
        self.transform = transform
        self.ingress = ingress
        self.egress = egress
    }
}
