import PersistenceKit

public extension SyncManifest {
    /// Decide what the observer does with `change`: send it (possibly as the
    /// retraction `authorizeOutboundChange` turns a denied update into),
    /// withhold it (a denied insert), or withhold it because the authorizer
    /// failed. Never throws.
    func outboundDecision(for change: TableChange) async -> OutboundDecision {
        do {
            guard let authorized = try await authorizeOutboundChange(change) else { return .withhold }
            return .send(authorized)
        } catch {
            return .withholdAfterError(error)
        }
    }
}
