import Foundation

extension GeniusLocusKit {
    func noteFactsPublished(in handle: EstateHandle) async throws {
        let next = try await dutyFactChangeCounter(in: handle) &+ 1
        try await estate(for: handle).setMeta(key: CalmSchedule.factChangeCounterKey, value: String(next))
    }
}
