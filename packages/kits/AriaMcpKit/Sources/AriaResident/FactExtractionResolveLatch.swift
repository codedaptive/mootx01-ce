// FactExtractionResolveLatch.swift

import Foundation
import GeniusLocusKit

/// Gates the preference-reconciliation loop's Signal 14 spec build so the
/// "no extractor is available" notice prints once per start and once per state
/// change (ARIA_MCP_SPEC 8.5.3), not once per tick.
///
/// While the fact-extraction switch is on and no Signal 14 is registered,
/// `reconcilePreferenceSignal` would call `makeSpec` every tick, and each call
/// re-runs the extractor factory and `resolveFactExtractionCycle`, which prints
/// the notice. The latch is set when `makeSpec` returns `nil`, and while it is
/// set the build is skipped and `nil` returned. An off tick or a registered
/// signal clears it, so the next entry builds again.
///
/// The latch starts set when start itself already resolved with the switch on
/// and found nothing to register: that resolution printed a no-extractor or
/// activation-failure line.
///
/// Trade-off: while the switch stays on and nothing is registered, the factory
/// is not re-called, so an extractor staged after start is picked up at the
/// next off-to-on flip or at the next restart.
///
/// A spec that builds but whose registration then throws leaves the latch
/// clear, so the next enabled tick builds and tries to register it again.
struct FactExtractionResolveLatch: Sendable {
    private var latched: Bool

    init(startSetting: EstatePreferenceValue, startCycleResolved: Bool, startSignalRegistered: Bool) {
        latched = startSetting == .on && !startCycleResolved && !startSignalRegistered
    }

    /// Reconciles Signal 14 through `AriaResident.reconcilePreferenceSignal`,
    /// calling `makeSpec` only when the latch is clear.
    mutating func reconcile(
        enabled: Bool,
        ids: inout [String: SignalID],
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date,
        makeSpec: () async -> SignalSpec?
    ) async throws {
        let name = FactExtractionSignal.signalName
        if !enabled { latched = false }
        try await AriaResident.reconcilePreferenceSignal(
            name: name, enabled: enabled, ids: &ids, kit: kit, handle: handle, now: now
        ) {
            if latched { return nil }
            let spec = await makeSpec()
            latched = spec == nil
            return spec
        }
        if ids[name] != nil { latched = false }
    }
}
