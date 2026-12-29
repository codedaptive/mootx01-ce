import ConvergenceKit
import Foundation

/// An approved metadata-only receiver session. The same bounded recovery runs
/// after apply and on every ambient sync beat, including an empty pull/restart.
public struct DerivationSyncSession: Sendable {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle
    public let policies: DerivationReceiverPolicies
    public init(kit: GeniusLocusKit, handle: EstateHandle, policies: DerivationReceiverPolicies) {
        self.kit = kit; self.handle = handle; self.policies = policies
    }
    public func installing(on manifest: SyncManifest) -> SyncManifest {
        var configured = manifest
        let previous = manifest.postApplyIntegrityHook
        configured.postApplyIntegrityHook = { batch in
            // Hooks are deliberately nonfatal to the transport's committed rows.
            // If a prior hook fails, the next independent recovery retries us.
            try await previous?(batch)
            _ = try await recover(now: Date())
        }
        return configured
    }
    @discardableResult
    public func recover(now: Date, limit: Int = 64) async throws -> DerivationReceiverReport {
        try await kit.reconcileDerivedArtifacts(handle, limit: limit, now: now, policies: policies)
    }
}
