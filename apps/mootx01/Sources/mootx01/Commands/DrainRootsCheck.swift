import Foundation
import GeniusLocusKit

/// Whether the estate still owes its Merkle root rebuild once drain's settle passes are done.
enum DrainRootsCheck {
    /// Pays the root rebuild once more when `merkle_rollup_pending` reads "1", then answers whether it still does.
    static func stillOwed(
        kit: GeniusLocusKit, handle: EstateHandle, clock: @escaping @Sendable () -> Date,
        log: @escaping @Sendable (String) -> Void
    ) async -> Bool {
        switch await rollupPending(kit: kit, handle: handle) {
        case false?: return false
        case nil: return true
        case true?: break
        }
        do {
            try await kit.payDutyUntilSettled(.rootRebuild, in: handle, now: clock(), progress: { report in
                log("mootx01 drain: root-rebuild — \(report.unitsPaid) paid, \(report.remainingDebt) remaining")
            }, clock: clock)
        } catch {
            log("mootx01 drain warning: root-rebuild settle error: \(error) — continuing")
        }
        return await rollupPending(kit: kit, handle: handle) ?? true
    }

    /// The meta flag as a Bool; false for a closed estate, nil for any other read error.
    private static func rollupPending(kit: GeniusLocusKit, handle: EstateHandle) async -> Bool? {
        do {
            return try await kit.meta(in: handle, key: "merkle_rollup_pending") == "1"
        } catch {
            return ClosedEstateLine.line(command: "drain", step: "root-rebuild check", error: error) == nil ? nil : false
        }
    }
}
