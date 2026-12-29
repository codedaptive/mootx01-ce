import Foundation
import MootProductIdentity
import SubstrateTypes
import OSLog
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

extension EstateBranch {
    func compareToParent(over interval: DateInterval, now: Date) async throws -> DifferentialReport {
        let frame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        )
        let currentRows = try await recall(frame, now: now)
        let currentIDs = Set(currentRows.map(\.id))

        let newIDs = currentIDs.subtracting(snapshotIDs)
        let withdrawnIDs = snapshotIDs.subtracting(currentIDs)

        return DifferentialReport(
            newInBranch: Array(newIDs),
            modifiedInBranch: [],
            withdrawnInBranch: Array(withdrawnIDs),
            period: interval
        )
    }
}
