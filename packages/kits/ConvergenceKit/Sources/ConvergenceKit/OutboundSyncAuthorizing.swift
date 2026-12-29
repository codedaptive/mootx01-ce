import PersistenceKit

/// An owning domain's current export decision. Injected locally through the
/// manifest; never serialized and never inferred from remote sensitivity fields.
/// permitsOutbound must return and must not await this engine (no enable, disable, push or pull on the same
/// engine from inside it): disable() waits for an authorizer call in flight, and an enable/disable queued
/// behind it waits as long, so a call that waits for the engine never returns.
public protocol OutboundSyncAuthorizing: Sendable {
    func permitsOutbound(table: String, values: [String: TypedValue]) async throws -> Bool
}
