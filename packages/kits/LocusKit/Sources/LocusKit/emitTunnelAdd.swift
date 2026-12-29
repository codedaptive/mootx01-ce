import Foundation
import IntellectusLib

// MARK: - Tunnel telemetry

/// Emit a tunnel-add metric.
///
/// Called at the end of `DrawerStore.addTunnel`, after `addTunnelAudited`
/// commits, and once per created result after `fileAtomicConflictProposals`
/// commits (LOCUSKIT_SPEC § 10).
///
/// `locuskit.tunnel.add_count`: one unit per successful tunnel insertion.
///
/// Tags: `estate`.
///
/// - Parameters:
///   - now: The inserted tunnel's `filedAt` in epoch seconds (S-92).
///   - estateTag: The estate UUID string.
@inline(__always)
func emitTunnelAdd(now: Double, estateTag: String) {
    // Count: tracks link density growth between drawers.
    Intellectus.report(.metric(
        name: "locuskit.tunnel.add_count",
        value: 1.0,
        tags: ["estate": estateTag],
        ts: now
    ))
}
