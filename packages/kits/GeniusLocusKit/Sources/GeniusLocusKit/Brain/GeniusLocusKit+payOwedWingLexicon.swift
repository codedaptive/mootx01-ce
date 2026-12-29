import CorpusKitProviders
import Foundation

extension GeniusLocusKit {
    func payOwedWingLexicon(_ handle: EstateHandle, wingID: String, budget: Int, now: Date,
                            since openGeneration: UInt64?, marks: inout [DutyCensusMark]) async throws -> Bool {
        var revision = ""
        do {
            let eligible = try await wingLexiconEligible(handle, wingID: wingID, maxDocuments: budget)
            let cohort = try await wingLexiconDocuments(handle, eligible)
            revision = wingLexiconRevision(cohort, wingID: wingID)
            let hold = WingLexiconHold(revision: revision, budget: budget)
            let held = dutyCensusByHandle[handle]?.wingLexiconHolds[wingID]
            if held == hold || !(3...budget).contains(cohort.count) {
                try refuseOwedWing(wingID, hold: hold, in: handle, since: openGeneration, marks: &marks)
                return false
            }
            if held != nil {
                try requireStillOpen(handle, since: openGeneration)
                marks.append(.unheld(wingID))
            }
            let report = try await buildWingLexicon(handle, wingID: wingID, cohort: cohort,
                membership: wingLexiconMembership(eligible), now: now, maxDocuments: budget)
            if report.completed {
                try requireStillOpen(handle, since: openGeneration)
                marks.append(.paid(wingID))
                return true
            }
            try refuseOwedWing(wingID, hold: nil, in: handle, since: openGeneration, marks: &marks)
            return false
        } catch WingLexiconError.workLimit {
            try refuseOwedWing(wingID, hold: WingLexiconHold(revision: revision, budget: budget),
                               in: handle, since: openGeneration, marks: &marks)
            return false
        }
    }

    private func refuseOwedWing(_ wingID: String, hold: WingLexiconHold?, in handle: EstateHandle,
                                since openGeneration: UInt64?, marks: inout [DutyCensusMark]) throws {
        try requireStillOpen(handle, since: openGeneration)
        if let hold { marks.append(.held(wingID, hold)) }
        marks.append(.refused(wingID))
    }

    private func requireStillOpen(_ handle: EstateHandle, since openGeneration: UInt64?) throws {
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
    }
}
