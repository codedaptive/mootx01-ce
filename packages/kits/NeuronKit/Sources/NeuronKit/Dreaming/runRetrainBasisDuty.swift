import Foundation
import GeniusLocusKit
import OSLog

func runRetrainBasisDuty(
    kit: GeniusLocusKit,
    handle: EstateHandle,
    reason: RetrainBasisReason,
    now: Date,
    log: Logger,
    prefix: String,
    retrained: String
) async throws -> Bool {
    try await kit.enqueueRetrainBasis(reason: reason, in: handle, now: now)
    let report = try await kit.drainDuty(.retrainBasis, in: handle, now: now)
    if report.leaseHeld {
        log.info(
            "\(prefix, privacy: .public): skipped for estate \(handle.estateUUID, privacy: .public): another process holds the retrain-basis claim lease; baseline not advanced"
        )
        return false
    }
    guard report.jobsRun > 0 else {
        log.info(
            "\(prefix, privacy: .public): no retrain job ran for estate \(handle.estateUUID, privacy: .public); baseline not advanced"
        )
        return false
    }
    let completed = report.retrainOutcome == .completed
    log.info(
        "\(prefix, privacy: .public): \(retrained, privacy: .public) for estate \(handle.estateUUID, privacy: .public) (completed: \(completed, privacy: .public))"
    )
    return completed
}
