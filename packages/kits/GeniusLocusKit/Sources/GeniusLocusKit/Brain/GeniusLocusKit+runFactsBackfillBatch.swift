import Foundation

extension GeniusLocusKit {
    func runFactsBackfillBatch(_ handle: EstateHandle,
                               now: Date) async throws -> (written: Int, advanced: Bool, gaveWay: Bool) {
        let openGeneration = derivedRebuildGenerations[handle]
        let estate = try estate(for: handle)
        if dutyCountGivesWay() { return (0, false, true) }
        let ran = try await readFactsBackfillPage(estate, after: factsBackfillCursors[handle])
        let written = try await writeFactsBackfill(estate, ran: ran, now: now)
        if isSameOpen(handle, openGeneration) { factsBackfillCursors[handle] = ran.next }
        return (written, ran.read > 0, false)
    }
}
