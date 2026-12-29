// The lease-aware reclaim of orphaned duty claims: run once per mount of a
// durable duty queue (`ensureDreamingQueue`) and by `reclaimStaleDutyJobs`.

import QueueKit

extension GeniusLocusKit {
    /// Reset to "new" the in-flight jobs on every duty stream whose claim
    /// lease this call can take (`DutyClaimLease`): no live holder has it,
    /// so the claims are a dead process's. A stream whose lease another live
    /// holder has is left alone. Non-fatal: a stream whose lease cannot be
    /// asked for, or whose reclaim fails, is logged and skipped. Returns the
    /// count reclaimed.
    @discardableResult
    func reclaimDutyClaims(_ handle: EstateHandle, queue: QueueKit) async -> Int {
        var total = 0
        for kind in DutyKind.allCases {
            switch await acquireDutyClaimLease(kind, in: handle) {
            case .heldByOther:
                continue
            case .unavailable(let reason):
                GLKLog.kit.error(
                    "duty \(kind.rawValue, privacy: .public) claim lease unavailable, claims not reclaimed (estate \(handle.estateUUID, privacy: .public)): \(reason, privacy: .public)")
            case .held(let lease):
                do {
                    total += try await queue.reclaimInFlight(stream: kind.streamID)
                } catch {
                    GLKLog.kit.error(
                        "duty \(kind.rawValue, privacy: .public) reclaim failed (estate \(handle.estateUUID, privacy: .public)): \(String(describing: error), privacy: .public)")
                }
                lease.release()
            }
        }
        if total > 0 {
            GLKLog.kit.info(
                "reclaimed \(total) orphaned duty job(s) for estate \(handle.estateUUID, privacy: .public)")
        }
        return total
    }
}
