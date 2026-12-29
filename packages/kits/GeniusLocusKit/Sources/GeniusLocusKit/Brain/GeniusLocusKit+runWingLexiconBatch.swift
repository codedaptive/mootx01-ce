import Foundation

extension GeniusLocusKit {
    func runWingLexiconBatch(_ handle: EstateHandle, now: Date) async throws -> Int {
        let openGeneration = derivedRebuildGenerations[handle]
        let budget = wingLexiconBudget
        var marks: [DutyCensusMark] = []
        var paid = 0
        for wingID in try await dutyOwedScopes(.wingLexicon, in: handle, now: now) {
            if dutyCountGivesWay() {
                marks.append(.batchRan)
                break
            }
            if try await payOwedWingLexicon(handle, wingID: wingID, budget: budget, now: now,
                                            since: openGeneration, marks: &marks) {
                paid = 1
                break
            }
        }
        applyDutyCensusMarks(marks, .wingLexicon, in: handle)
        return paid
    }
}
