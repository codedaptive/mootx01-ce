import Foundation
import LocusKit

extension GeniusLocusKit {
    func writeFactsBackfill(_ estate: LocusKit.Estate, ran: FactsBackfillRan, now: Date) async throws -> Int {
        var written = 0
        for (id, facts) in ran.facts {
            guard let drawer = try await estate.getDrawers(ids: [id]).first(where: { $0.id == id }),
                  drawer.tombstonedAt == nil, drawer.sscFacts == nil else { continue }
            written += try await estate.setSSCFacts(facts, for: id, now: now)
        }
        return written
    }
}
