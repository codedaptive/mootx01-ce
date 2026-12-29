import Foundation

public extension GeniusLocusKit {
    func backfillSSCFacts(handle: EstateHandle, now: Date) async throws -> Int {
        let estate = try estate(for: handle)
        var written = 0
        var cursor: String?
        repeat {
            let ran = try await readFactsBackfillPage(estate, after: cursor)
            written += try await writeFactsBackfill(estate, ran: ran, now: now)
            cursor = ran.next
        } while cursor != nil
        return written
    }
}
